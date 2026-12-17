use crate::config::Config;
use crate::config::Indentation;

#[derive(PartialEq)]
pub(crate) enum Step {
    Comment(String),
    Dedent,
    Format(rnix::SyntaxElement),
    FormatWider(rnix::SyntaxElement),
    Indent,
    NewLine,
    Pad,
    Token(rnix::SyntaxKind, String),
    Whitespace,
}

#[derive(Clone)]
pub(crate) struct BuildCtx {
    pub config:                       Config,
    pub fitting_in_single_line_depth: usize,
    pub force_wide:                   bool,
    pub force_wide_success:           bool,
    pub indentation:                  usize,
    pub pos_old:                      crate::position::Position,
    /// Column where the next output character goes (for `max_width`)
    pub out_column:                   usize,
    pub path:                         String,
    pub vertical:                     bool,
    /// Byte ranges (start inclusive, end exclusive) of source lines that must
    /// be kept verbatim and not reformatted, as requested by
    /// `# alejandra-disable-line` / `# alejandra-disable-start` /
    /// `# alejandra-disable-end` comments.
    pub excluded_ranges:              Vec<(u32, u32)>,
    /// Memoizes trial formats made by `utils`, which would otherwise be
    /// repeated (once per ancestor) and make nesting exponential.
    pub trial_cache:                  TrialCache,
}

pub(crate) type TrialCache = std::rc::Rc<
    std::cell::RefCell<
        std::collections::HashMap<TrialKey, std::rc::Rc<String>>,
    >,
>;

/// Everything that can influence the output of formatting a node.
#[derive(Eq, Hash, PartialEq)]
pub(crate) struct TrialKey {
    pub start:       u32,
    pub end:         u32,
    pub kind:        u16,
    pub indentation: usize,
    pub depth:       usize,
    pub column:      usize,
    pub out_column:  usize,
    pub vertical:    bool,
}

impl BuildCtx {
    /// Compute the indent string for the current indentation level,
    /// respecting the configured indentation style.
    pub(crate) fn indent_str(&self) -> String {
        self.indent_unit().repeat(self.indentation)
    }

    /// The string of one indentation level, respecting the configured
    /// indentation style.
    pub(crate) fn indent_unit(&self) -> &'static str {
        match self.config.indentation {
            Indentation::FourSpaces => "    ",
            Indentation::Tabs => "\t",
            Indentation::TwoSpaces => "  ",
        }
    }
}

pub(crate) fn build(
    build_ctx: &mut BuildCtx,
    element: rnix::SyntaxElement,
) -> Option<rowan::GreenNode> {
    let mut builder = rowan::GreenNodeBuilder::new();

    build_step(&mut builder, build_ctx, &crate::builder::Step::Format(element));

    if build_ctx.force_wide {
        if build_ctx.force_wide_success {
            Some(builder.finish())
        } else {
            None
        }
    } else {
        Some(builder.finish())
    }
}

fn build_step(
    builder: &mut rowan::GreenNodeBuilder,
    build_ctx: &mut BuildCtx,

    step: &crate::builder::Step,
) {
    if build_ctx.force_wide && !build_ctx.force_wide_success {
        return;
    }

    match step {
        crate::builder::Step::Comment(text) => {
            let mut lines: Vec<String> =
                text.lines().map(|line| line.trim_end().to_string()).collect();

            let indent = build_ctx.indent_str();
            lines = lines
                .iter()
                .enumerate()
                .map(|(index, line)| {
                    if index == 0 || line.is_empty() {
                        line.to_string()
                    } else {
                        format!("{}{}", indent, line)
                    }
                })
                .collect();

            let text = lines.join("\n");
            advance(build_ctx, &text);
            add_token(builder, rnix::SyntaxKind::TOKEN_COMMENT, &text);
        }
        crate::builder::Step::Dedent => {
            build_ctx.indentation -= 1;
        }
        crate::builder::Step::Format(element) => {
            format(builder, build_ctx, element);
        }
        crate::builder::Step::FormatWider(element) => {
            format_wider(builder, build_ctx, element);
        }
        crate::builder::Step::Indent => {
            build_ctx.indentation += 1;
        }
        crate::builder::Step::NewLine => {
            build_ctx.force_wide_success = false;
            build_ctx.out_column = 0;

            add_token(builder, rnix::SyntaxKind::TOKEN_WHITESPACE, "\n");
        }
        crate::builder::Step::Pad => {
            if build_ctx.indentation > 0 {
                let text = build_ctx.indent_str();
                advance(build_ctx, &text);
                add_token(builder, rnix::SyntaxKind::TOKEN_WHITESPACE, &text);
            }
        }
        crate::builder::Step::Token(kind, text) => {
            advance(build_ctx, text);
            add_token(builder, *kind, text);
        }
        crate::builder::Step::Whitespace => {
            build_ctx.out_column += 1;
            add_token(builder, rnix::SyntaxKind::TOKEN_WHITESPACE, " ");
        }
    }
}

/// Moves `out_column` after `text` has been written.
fn advance(build_ctx: &mut BuildCtx, text: &str) {
    match text.rfind('\n') {
        Some(index) => {
            build_ctx.out_column = text[index + 1..].chars().count();
        }
        None => build_ctx.out_column += text.chars().count(),
    }
}

fn add_token(
    builder: &mut rowan::GreenNodeBuilder,
    kind: rnix::SyntaxKind,
    text: &str,
) {
    builder.token(rowan::SyntaxKind(kind as u16), text);
}

/// Whether the byte range of `element` lies fully within an excluded range.
fn is_excluded(build_ctx: &BuildCtx, element: &rnix::SyntaxElement) -> bool {
    let range = element.text_range();
    let start: u32 = range.start().into();
    let end: u32 = range.end().into();
    build_ctx.excluded_ranges.iter().any(|(range_start, range_end)| {
        start >= *range_start && end <= *range_end
    })
}

/// Emit `element` and all of its descendants verbatim, using their original
/// source text, so that excluded code is kept exactly as it was written.
fn emit_verbatim(
    builder: &mut rowan::GreenNodeBuilder,
    build_ctx: &mut BuildCtx,
    element: &rnix::SyntaxElement,
) {
    match element {
        rnix::SyntaxElement::Node(node) => {
            builder.start_node(rowan::SyntaxKind(node.kind() as u16));
            for child in node.children_with_tokens() {
                emit_verbatim(builder, build_ctx, &child);
            }
            builder.finish_node();
        }
        rnix::SyntaxElement::Token(token) => {
            let text = token.text();
            advance(build_ctx, text);
            add_token(builder, token.kind(), text);
            build_ctx.pos_old.update(text);
        }
    }
}

/// Collect every comment token of `node` (and its descendants) as
/// `(byte_start, byte_end, text)`.
fn collect_comments(
    node: &rnix::SyntaxNode,
    out: &mut Vec<(u32, u32, String)>,
) {
    for child in node.children_with_tokens() {
        match child {
            rnix::SyntaxElement::Node(node) => collect_comments(&node, out),
            rnix::SyntaxElement::Token(token) => {
                if token.kind() == rnix::SyntaxKind::TOKEN_COMMENT {
                    let range = token.text_range();
                    out.push((
                        range.start().into(),
                        range.end().into(),
                        token.text().to_string(),
                    ));
                }
            }
        }
    }
}

/// The byte range `[start, end)` of the source line that contains `pos`,
/// where `end` points just after the line's terminating newline (or the end
/// of the source).
fn line_range(code: &str, pos: usize) -> (u32, u32) {
    let start = code[..pos].rfind('\n').map_or(0, |index| index + 1);
    let end = code[pos..]
        .find('\n')
        .map(|offset| pos + offset + 1)
        .unwrap_or(code.len());
    (start as u32, end as u32)
}

/// Compute the source line ranges that must be kept verbatim, as requested by
/// `# alejandra-disable-line`, `# alejandra-disable-start` and
/// `# alejandra-disable-end` comments.
pub(crate) fn compute_excluded_ranges(
    code: &str,
    root: &rnix::SyntaxNode,
) -> Vec<(u32, u32)> {
    let mut comments: Vec<(u32, u32, String)> = Vec::new();
    collect_comments(root, &mut comments);

    let mut ranges: Vec<(u32, u32)> = Vec::new();
    let mut start_stack: Vec<u32> = Vec::new();

    for (start, _end, text) in comments {
        let lowered = text.to_ascii_lowercase();
        let (line_start, line_end) = line_range(code, start as usize);

        if lowered.contains("alejandra-disable-line") {
            ranges.push((line_start, line_end));
        } else if lowered.contains("alejandra-disable-start") {
            start_stack.push(line_start);
        } else if lowered.contains("alejandra-disable-end") {
            if let Some(block_start) = start_stack.pop() {
                ranges.push((block_start, line_end));
            }
        }
    }

    ranges
}

fn format(
    builder: &mut rowan::GreenNodeBuilder,
    build_ctx: &mut BuildCtx,
    element: &rnix::SyntaxElement,
) {
    let kind = element.kind();

    if is_excluded(build_ctx, element) {
        emit_verbatim(builder, build_ctx, element);
        return;
    }

    match element {
        rnix::SyntaxElement::Node(node) => {
            builder.start_node(rowan::SyntaxKind(kind as u16));

            let rule = match kind {
                // a b
                rnix::SyntaxKind::NODE_APPLY => crate::rules::apply::rule,

                // assert a; b
                rnix::SyntaxKind::NODE_ASSERT => crate::rules::scoped::rule,

                // a.b.c
                rnix::SyntaxKind::NODE_ATTRPATH => crate::rules::dotted,

                // a = b;
                rnix::SyntaxKind::NODE_ATTRPATH_VALUE => {
                    crate::rules::key_value::rule
                }

                // { }
                rnix::SyntaxKind::NODE_ATTR_SET => crate::rules::attr_set::rule,

                // a $op b
                rnix::SyntaxKind::NODE_BIN_OP => crate::rules::bin_op::rule,

                // __loc__ (current position)
                rnix::SyntaxKind::NODE_CUR_POS => crate::rules::default,

                // ${a} (interpolation but for NODE_SELECT)
                rnix::SyntaxKind::NODE_DYNAMIC => crate::rules::dynamic::rule,

                //
                rnix::SyntaxKind::NODE_HAS_ATTR => crate::rules::default,

                // $identifier
                rnix::SyntaxKind::NODE_IDENT => crate::rules::default,
                rnix::SyntaxKind::NODE_IDENT_PARAM => crate::rules::default,

                // if a then b else c
                rnix::SyntaxKind::NODE_IF_ELSE => crate::rules::if_else::rule,

                // inherit NODE_INHERIT_FROM? b+ ;
                rnix::SyntaxKind::NODE_INHERIT => crate::rules::inherit::rule,

                // ( a )
                rnix::SyntaxKind::NODE_INHERIT_FROM => {
                    crate::rules::paren::rule
                }

                // ${a}
                rnix::SyntaxKind::NODE_INTERPOL => crate::rules::paren::rule,

                // a: b
                rnix::SyntaxKind::NODE_LAMBDA => crate::rules::lambda::rule,

                // let { }
                rnix::SyntaxKind::NODE_LEGACY_LET => crate::rules::default,

                // let NODE_KEY_VALUE* in b;
                rnix::SyntaxKind::NODE_LET_IN => crate::rules::let_in::rule,

                // [ ... ]
                rnix::SyntaxKind::NODE_LIST => crate::rules::list::rule,

                // 1 | true | null
                rnix::SyntaxKind::NODE_LITERAL => crate::rules::default,

                // ( a )
                rnix::SyntaxKind::NODE_PAREN => crate::rules::paren::rule,

                // a | a ? b
                rnix::SyntaxKind::NODE_PAT_BIND => crate::rules::pat_bind::rule,

                // NODE_PAT_BIND | TOKEN_ELLIPSIS
                rnix::SyntaxKind::NODE_PAT_ENTRY => {
                    crate::rules::pat_entry::rule
                }

                // /path/to/${a} (absolute path)
                rnix::SyntaxKind::NODE_PATH_ABS => crate::rules::default,

                // ~/ (home path)
                rnix::SyntaxKind::NODE_PATH_HOME => crate::rules::default,

                // /path/to/${a} (relative path)
                rnix::SyntaxKind::NODE_PATH_REL => crate::rules::default,

                // <path> (search path)
                rnix::SyntaxKind::NODE_PATH_SEARCH => crate::rules::default,

                // { NODE_PAT_ENTRY* }
                rnix::SyntaxKind::NODE_PATTERN => crate::rules::pattern::rule,

                // implementation detail of rowan
                rnix::SyntaxKind::NODE_ROOT => crate::rules::root::rule,

                // a.b | a.NODE_DYNAMIC
                rnix::SyntaxKind::NODE_SELECT => crate::rules::dotted,

                // "..." || ''...''
                rnix::SyntaxKind::NODE_STRING => crate::rules::string::rule,

                // !a
                rnix::SyntaxKind::NODE_UNARY_OP => crate::rules::default,

                // with a; b
                rnix::SyntaxKind::NODE_WITH => crate::rules::scoped::rule,
                kind => {
                    panic!(
                        "Missing rule for {:?} at: {}",
                        kind, build_ctx.path
                    );
                }
            };

            // A string is never broken to fit a width: `${ }` stays tight
            let max_width = build_ctx.config.max_width;
            if kind == rnix::SyntaxKind::NODE_STRING {
                build_ctx.config.max_width = None;
            }

            for step in rule(build_ctx, node) {
                build_step(builder, build_ctx, &step);
            }

            build_ctx.config.max_width = max_width;

            builder.finish_node();
        }
        rnix::SyntaxElement::Token(token) => {
            let text = token.text();
            advance(build_ctx, text);
            add_token(builder, kind, text);
            build_ctx.pos_old.update(text);
        }
    }
}

fn format_wider(
    builder: &mut rowan::GreenNodeBuilder,
    build_ctx: &mut BuildCtx,
    element: &rnix::SyntaxElement,
) {
    match element {
        rnix::SyntaxElement::Node(node) => {
            let mut build_ctx_clone = build_ctx.clone();

            build_ctx_clone.vertical =
                !fits_in_single_line(build_ctx, node.clone().into());

            format(builder, &mut build_ctx_clone, element);
            build_ctx.out_column = build_ctx_clone.out_column;

            // A line break inside means that it does not fit in a single line
            build_ctx.force_wide_success = build_ctx_clone.force_wide_success;
        }
        rnix::SyntaxElement::Token(_) => {
            format(builder, build_ctx, element);
        }
    };
}

fn is_comparison(element: &rnix::SyntaxElement) -> bool {
    element.as_node().is_some_and(|node| {
        node.kind() == rnix::SyntaxKind::NODE_BIN_OP
            && node.children_with_tokens().any(|child| {
                matches!(
                    child.kind(),
                    rnix::SyntaxKind::TOKEN_EQUAL
                        | rnix::SyntaxKind::TOKEN_NOT_EQUAL
                        | rnix::SyntaxKind::TOKEN_LESS
                        | rnix::SyntaxKind::TOKEN_LESS_OR_EQ
                        | rnix::SyntaxKind::TOKEN_MORE
                        | rnix::SyntaxKind::TOKEN_MORE_OR_EQ
                )
            })
    })
}

pub(crate) fn fits_in_single_line(
    build_ctx_old: &crate::builder::BuildCtx,
    element: rnix::SyntaxElement,
) -> bool {
    let mut build_ctx = crate::builder::BuildCtx {
        force_wide: true,
        force_wide_success: true,
        vertical: false,
        ..build_ctx_old.clone()
    };

    build_ctx.fitting_in_single_line_depth += 1;

    if build_ctx.fitting_in_single_line_depth >= 2 {
        return true;
    }

    let comparison = is_comparison(&element);
    let built = build(&mut build_ctx, element);

    build_ctx.fitting_in_single_line_depth -= 1;

    let fits = match (built, build_ctx.config.max_width) {
        // A comparison is never split to fit a width
        (built, Some(_)) if comparison => built.is_some(),
        (Some(built), Some(max_width)) => {
            build_ctx.out_column
                + built.to_string().chars().count()
                <= max_width
        }
        (built, _) => built.is_some(),
    };

    fits
}

pub(crate) fn make_isolated_token(
    kind: rnix::SyntaxKind,
    text: &str,
) -> rnix::SyntaxToken {
    use rowan::Language;

    let mut builder = rowan::GreenNodeBuilder::new();
    builder.start_node(rnix::NixLanguage::kind_to_raw(
        rnix::SyntaxKind::NODE_ROOT,
    ));
    builder.token(rnix::NixLanguage::kind_to_raw(kind), text);
    builder.finish_node();

    let node = builder.finish();

    rnix::SyntaxNode::new_root(node).first_token().unwrap()
}
