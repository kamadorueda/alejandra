pub(crate) fn rule(
    build_ctx: &crate::builder::BuildCtx,
    node: &rnix::SyntaxNode,
) -> Vec<crate::builder::Step> {
    let mut steps = Vec::new();

    let mut children = crate::children::Children::new(build_ctx, node);

    let vertical = build_ctx.vertical
        || children.has_comments()
        || children.has_newlines();

    // a
    let child = children.get_next().unwrap();
    let child_key = child.clone();
    if vertical {
        steps.push(crate::builder::Step::FormatWider(child));
    } else {
        steps.push(crate::builder::Step::Format(child));
    }

    // /**/
    let mut comment = false;
    children.drain_trivia(|element| match element {
        crate::children::Trivia::Comment(text) => {
            comment = true;
            steps.push(crate::builder::Step::NewLine);
            steps.push(crate::builder::Step::Pad);
            steps.push(crate::builder::Step::Comment(text));
        }
        crate::children::Trivia::Whitespace(_) => {}
    });
    if comment {
        steps.push(crate::builder::Step::NewLine);
        steps.push(crate::builder::Step::Pad);
    } else {
        steps.push(crate::builder::Step::Whitespace);
    }

    // peek: =
    let child_equal = children.get_next().unwrap();

    // peek: /**/
    let mut comments_before = Vec::new();
    let mut newlines = false;
    children.drain_trivia(|element| match element {
        crate::children::Trivia::Comment(text) => comments_before.push(text),
        crate::children::Trivia::Whitespace(text) => {
            if !build_ctx.config.strict
                && crate::utils::count_newlines(&text) > 0
            {
                newlines = true;
            }
        }
    });

    // peek: expr
    let child_expr = children.get_next().unwrap();

    // Superfluous parens can be removed: `a = (x);` -> `a = x;`
    let child_expr =
        if matches!(child_expr.kind(), rnix::SyntaxKind::NODE_PAREN) {
            // Spaces inside the parens are not a reason to keep them,
            // a newline is: the user decides there. Except around an unary
            // operator, where the parens rule drops the newline
            let node = child_expr.as_node().unwrap();
            let is_unary_op = node
                .children()
                .any(|child| child.kind() == rnix::SyntaxKind::NODE_UNARY_OP);
            let mut children: Vec<rnix::SyntaxElement> = node
                .children_with_tokens()
                .filter(|element| {
                    element.kind() != rnix::SyntaxKind::TOKEN_WHITESPACE
                        || (!is_unary_op && element.to_string().contains('\n'))
                })
                .collect();

            if children.len() == 3 {
                children.swap_remove(1)
            } else {
                child_expr
            }
        } else {
            child_expr
        };

    // peek: /**/
    let mut comments_after = Vec::new();
    children.drain_trivia(|element| match element {
        crate::children::Trivia::Comment(text) => {
            comments_after.push(crate::builder::Step::Comment(text))
        }
        crate::children::Trivia::Whitespace(_) => {}
    });

    // A one-line block comment between `=` and a string, with no line
    // break, stays there: `a = /* sh */ ''...'';` (an editor hint)
    let inline_hint = !newlines
        && comments_after.is_empty()
        && matches!(child_expr.kind(), rnix::SyntaxKind::NODE_STRING)
        && matches!(
            comments_before.as_slice(),
            [text] if text.starts_with("/*") && !text.contains('\n')
        );

    // =
    let mut dedent = false;
    steps.push(crate::builder::Step::Format(child_equal));

    // A chain of `with` (or `assert`) on more than one line, or one that
    // ends in a `let`, starts on its own line, so the next `with` (or the
    // `let`) is not at the level of the key:
    //   a =
    //     with pkgs;
    //     with lib; {
    let is_scope = |kind| {
        matches!(
            kind,
            rnix::SyntaxKind::NODE_ASSERT | rnix::SyntaxKind::NODE_WITH
        )
    };
    let is_multiline_scope_chain = vertical
        && is_scope(child_expr.kind())
        && child_expr
            .as_node()
            .and_then(|node| node.children().last())
            .is_some_and(|body| {
                is_scope(body.kind())
                    || matches!(body.kind(), rnix::SyntaxKind::NODE_LET_IN)
            })
        && !crate::builder::fits_in_single_line(build_ctx, child_expr.clone());

    // `concat_without_indent`: `a = {` ... `}\n// {` ... `};`
    let is_concat_without_indent = vertical
        && build_ctx.config.concat_without_indent
        && is_multiline_concat(build_ctx, &child_expr);

    // `let_on_new_line`: a `let` on many lines starts on a line of its own
    let is_let_on_new_line =
        vertical && crate::rules::let_in::on_new_line(build_ctx, &child_expr);

    // A line break after `=` stays when the input has it, and the value
    // is a string, a function or a function application whose first line
    // would make the line longer than 80 characters (#368, #271, #386):
    //   a =
    //     "a very long string";
    let keeps_long_line_break = vertical
        && newlines
        && comments_before.is_empty()
        && comments_after.is_empty()
        && match child_expr.kind() {
            rnix::SyntaxKind::NODE_LAMBDA | rnix::SyntaxKind::NODE_STRING => {
                match (
                    crate::utils::single_line_width(build_ctx, child_key),
                    crate::utils::single_line_width(
                        build_ctx,
                        child_expr.clone(),
                    ),
                ) {
                    (Some(key), Some(expr)) => {
                        // `key = expr;`
                        crate::utils::indentation_width(build_ctx)
                            + key
                            + 3
                            + expr
                            + 1
                            > 80
                    }
                    _ => false,
                }
            }
            // The first line of the application, on the line of `=`
            rnix::SyntaxKind::NODE_APPLY => {
                match crate::utils::single_line_width(build_ctx, child_key) {
                    Some(key) => {
                        let build_ctx = crate::builder::BuildCtx {
                            vertical: !crate::builder::fits_in_single_line(
                                build_ctx,
                                child_expr.clone(),
                            ),
                            ..build_ctx.clone()
                        };
                        crate::utils::indentation_width(&build_ctx)
                            + key
                            + 3
                            + crate::utils::first_line_width(
                                &build_ctx,
                                child_expr.clone(),
                            )
                            > 80
                    }
                    None => false,
                }
            }
            _ => false,
        };

    if vertical {
        if (!comments_before.is_empty() && !inline_hint)
            || !comments_after.is_empty()
            || is_multiline_scope_chain
            || is_let_on_new_line
            || keeps_long_line_break
        {
            dedent = true;
            steps.push(crate::builder::Step::Indent);
            steps.push(crate::builder::Step::NewLine);
            steps.push(crate::builder::Step::Pad);
        } else if is_concat_without_indent
            || matches!(
                child_expr.kind(),
                rnix::SyntaxKind::NODE_ASSERT
                    | rnix::SyntaxKind::NODE_ATTR_SET
                    | rnix::SyntaxKind::NODE_PAREN
                    | rnix::SyntaxKind::NODE_LAMBDA
                    | rnix::SyntaxKind::NODE_LET_IN
                    | rnix::SyntaxKind::NODE_LIST
                    | rnix::SyntaxKind::NODE_STRING
                    | rnix::SyntaxKind::NODE_WITH
            )
            || ((matches!(child_expr.kind(), rnix::SyntaxKind::NODE_APPLY)
                || crate::rules::bin_op::is_hanging_pipe_left_node(
                    build_ctx,
                    &child_expr,
                ))
                && {
                    // Measure the layout `FormatWider` will produce below,
                    // not the one inherited from the surroundings
                    let build_ctx = crate::builder::BuildCtx {
                        vertical: !crate::builder::fits_in_single_line(
                            build_ctx,
                            child_expr.clone(),
                        ),
                        ..build_ctx.clone()
                    };
                    crate::utils::second_through_penultimate_line_are_indented(
                        &build_ctx,
                        child_expr.clone(),
                        false,
                    ) && !crate::utils::last_line_is_dedented_argument(
                        &build_ctx,
                        child_expr.clone(),
                    ) && !(build_ctx.config.indent_arguments
                        && ends_in_plain_argument(&child_expr))
                })
        {
            steps.push(crate::builder::Step::Whitespace);
        } else {
            dedent = true;
            steps.push(crate::builder::Step::Indent);
            steps.push(crate::builder::Step::NewLine);
            steps.push(crate::builder::Step::Pad);
        }
    } else {
        steps.push(crate::builder::Step::Whitespace);
    }

    // /**/
    for text in comments_before {
        steps.push(crate::builder::Step::Comment(text));
        if inline_hint {
            steps.push(crate::builder::Step::Whitespace);
        } else {
            steps.push(crate::builder::Step::NewLine);
            steps.push(crate::builder::Step::Pad);
        }
    }

    // `semicolon_on_new_line`: the `;` of a value on many lines that starts
    // below `=` goes on a line of its own, at the level of the key
    let semicolon_on_new_line = vertical
        && dedent
        && build_ctx.config.semicolon_on_new_line
        && comments_after.is_empty()
        && !crate::builder::fits_in_single_line(build_ctx, child_expr.clone());

    // expr
    if vertical {
        steps.push(crate::builder::Step::FormatWider(child_expr));
        if !comments_after.is_empty() {
            steps.push(crate::builder::Step::NewLine);
            steps.push(crate::builder::Step::Pad);
        }
    } else {
        steps.push(crate::builder::Step::Format(child_expr));
    }

    // /**/
    for comment in comments_after {
        steps.push(comment);
        steps.push(crate::builder::Step::NewLine);
        steps.push(crate::builder::Step::Pad);
    }

    // ;
    let child = children.get_next().unwrap();
    if semicolon_on_new_line {
        steps.push(crate::builder::Step::Dedent);
        steps.push(crate::builder::Step::NewLine);
        steps.push(crate::builder::Step::Pad);
        steps.push(crate::builder::Step::Format(child));
    } else {
        steps.push(crate::builder::Step::Format(child));
        if dedent {
            steps.push(crate::builder::Step::Dedent);
        }
    }

    steps
}

/// Whether `element` is `a // b` or `a ++ b` (a chain too) whose first
/// operand is a set, a list or a string that does not fit on one line.
fn is_multiline_concat(
    build_ctx: &crate::builder::BuildCtx,
    element: &rnix::SyntaxElement,
) -> bool {
    let Some(node) = element.as_node() else { return false };

    if node.kind() != rnix::SyntaxKind::NODE_BIN_OP
        || !node.children_with_tokens().any(|child| {
            matches!(
                child.kind(),
                rnix::SyntaxKind::TOKEN_UPDATE | rnix::SyntaxKind::TOKEN_CONCAT
            )
        })
    {
        return false;
    }

    // The first operand of the chain
    let mut first = node.first_child().unwrap();
    while first.kind() == rnix::SyntaxKind::NODE_BIN_OP {
        first = first.first_child().unwrap();
    }

    matches!(
        first.kind(),
        rnix::SyntaxKind::NODE_ATTR_SET
            | rnix::SyntaxKind::NODE_LIST
            | rnix::SyntaxKind::NODE_STRING
    ) && !crate::builder::fits_in_single_line(build_ctx, first.into())
}

/// Whether `element` is a function application whose last argument is not
/// a set, a list, a string or a parenthesis (the arguments are then on
/// lines of their own, and the function does not hang from the `=`).
fn ends_in_plain_argument(element: &rnix::SyntaxElement) -> bool {
    element.as_node().is_some_and(|node| {
        node.kind() == rnix::SyntaxKind::NODE_APPLY
            && node.last_child().is_some_and(|last| {
                !matches!(
                    last.kind(),
                    rnix::SyntaxKind::NODE_ATTR_SET
                        | rnix::SyntaxKind::NODE_LIST
                        | rnix::SyntaxKind::NODE_STRING
                        | rnix::SyntaxKind::NODE_PAREN
                )
            })
    })
}
