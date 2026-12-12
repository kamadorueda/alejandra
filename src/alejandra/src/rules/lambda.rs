pub(crate) fn rule(
    build_ctx: &crate::builder::BuildCtx,
    node: &rnix::SyntaxNode,
) -> Vec<crate::builder::Step> {
    let mut steps = Vec::new();

    let mut children = crate::children::Children::new(build_ctx, node);

    let vertical = children.has_comments()
        || children.has_newlines()
        || build_ctx.vertical
        || node.children().last().is_some_and(|body| {
            let body = rnix::SyntaxElement::Node(body);
            crate::rules::let_in::on_new_line(build_ctx, &body)
                || crate::rules::let_in::scope_chain_ends_in_let(
                    build_ctx, &body,
                )
        });

    // a
    let child = children.get_next().unwrap();
    if vertical {
        steps.push(crate::builder::Step::FormatWider(child));
    } else {
        steps.push(crate::builder::Step::Format(child));
    }

    if let rnix::SyntaxKind::TOKEN_COMMENT
    | rnix::SyntaxKind::TOKEN_WHITESPACE =
        children.peek_next().unwrap().kind()
    {
        steps.push(crate::builder::Step::NewLine);
        steps.push(crate::builder::Step::Pad);
    }

    // /**/
    children.drain_trivia(|element| match element {
        crate::children::Trivia::Comment(text) => {
            steps.push(crate::builder::Step::Comment(text));
            steps.push(crate::builder::Step::NewLine);
            steps.push(crate::builder::Step::Pad);
        }
        crate::children::Trivia::Whitespace(_) => {}
    });

    // :
    let child = children.get_next().unwrap();
    steps.push(crate::builder::Step::Format(child));

    // /**/
    let mut comments = Vec::new();
    let mut newlines = 0;
    children.drain_trivia(|element| match element {
        crate::children::Trivia::Comment(text) => {
            comments.push(crate::builder::Step::Comment(text));
            newlines = 0;
        }
        crate::children::Trivia::Whitespace(text) => {
            newlines = crate::utils::count_newlines(&text);
        }
    });
    let comment = !comments.is_empty();

    // c
    let child = children.get_next().unwrap();
    if !comment
        && newlines > 0
        && node.children().next().is_some_and(|argument| {
            argument.kind() == rnix::SyntaxKind::NODE_PATTERN
        })
        && child.kind() == rnix::SyntaxKind::NODE_LAMBDA
    {
        if newlines > 1 {
            steps.push(crate::builder::Step::NewLine);
        }
        steps.push(crate::builder::Step::NewLine);
        steps.push(crate::builder::Step::Pad);
        steps.push(crate::builder::Step::FormatWider(child));
    } else if !comment
        && matches!(child.kind(), rnix::SyntaxKind::NODE_LAMBDA)
        && child.as_node().is_some_and(|lambda| {
            lambda.first_child().is_some_and(|argument| {
                argument.kind() == rnix::SyntaxKind::NODE_IDENT_PARAM
            })
        })
        && after_comment(node)
    {
        // Arguments that follow a comment keep one per line
        steps.push(crate::builder::Step::NewLine);
        steps.push(crate::builder::Step::Pad);
        steps.push(crate::builder::Step::FormatWider(child));
    } else if vertical {
        let let_on_new_line =
            crate::rules::let_in::on_new_line(build_ctx, &child)
                || crate::rules::let_in::scope_chain_ends_in_let(
                    build_ctx, &child,
                );
        if comment
            || let_on_new_line
            || !matches!(
                child.kind(),
                rnix::SyntaxKind::NODE_ATTR_SET
                    | rnix::SyntaxKind::NODE_PAREN
                    | rnix::SyntaxKind::NODE_LAMBDA
                    | rnix::SyntaxKind::NODE_LET_IN
                    | rnix::SyntaxKind::NODE_LIST
                    | rnix::SyntaxKind::NODE_LITERAL
                    | rnix::SyntaxKind::NODE_STRING
            )
        {
            // A function in the body keeps its comments aligned with its
            // argument, like the documented arguments of nixpkgs' lib
            let should_indent = if let_on_new_line {
                // At the top of the file the body does not move to the right
                !crate::rules::let_in::is_top_level(node)
            } else {
                !matches!(child.kind(), rnix::SyntaxKind::NODE_LAMBDA)
                    && build_ctx.indentation > 0
            };

            if should_indent {
                steps.push(crate::builder::Step::Indent);
            }

            for comment in comments {
                steps.push(crate::builder::Step::NewLine);
                steps.push(crate::builder::Step::Pad);
                steps.push(comment);
            }

            steps.push(crate::builder::Step::NewLine);
            steps.push(crate::builder::Step::Pad);
            steps.push(crate::builder::Step::FormatWider(child));
            if should_indent {
                steps.push(crate::builder::Step::Dedent);
            }
        } else {
            steps.push(crate::builder::Step::Whitespace);
            steps.push(crate::builder::Step::FormatWider(child));
        }
    } else {
        steps.push(crate::builder::Step::Whitespace);
        steps.push(crate::builder::Step::Format(child));
    }

    steps
}

/// Whether `node` is a lambda in the body of a chain of lambdas
/// (`a: b: c: d`) that has a comment between two of its arguments before it.
fn after_comment(node: &rnix::SyntaxNode) -> bool {
    let mut current = node.clone();

    while let Some(parent) = current.parent() {
        if parent.kind() != rnix::SyntaxKind::NODE_LAMBDA
            || parent.children().last().as_ref() != Some(&current)
        {
            return false;
        }

        if parent
            .children_with_tokens()
            .any(|element| element.kind() == rnix::SyntaxKind::TOKEN_COMMENT)
        {
            return true;
        }

        current = parent;
    }

    false
}
