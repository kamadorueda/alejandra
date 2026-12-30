use crate::config::Indentation;

const PLACEHOLDER: &str = "\
    4d13159079d76c1398db5f3ab0c62325\
    f884b545e63226f7ec8aad96c52e13e8\
    6b219abc9462c41b87e47344752e9940\
    abf9353565f69a5db5c672b89372b84c";

/// Returns the indentation unit to use inside `''..''` string content.
///
/// Nix only strips leading **spaces** when evaluating indented strings.
/// We must never use tabs in string content, even when the surrounding code
/// uses tab indentation. This ensures string values are preserved correctly.
fn string_content_indent_unit(indentation: Indentation) -> &'static str {
    match indentation {
        Indentation::FourSpaces => "    ",
        Indentation::Tabs | Indentation::TwoSpaces => "  ",
    }
}

/// Nix only strips spaces as indentation, so a line with a tab is content.
fn is_spaces_only(line: &str) -> bool {
    line.chars().all(|c| c == ' ')
}

/// Whether the string has `''\n` followed by a space, or `''\` at the end
/// of a line.
fn has_escaped_newline_before_spaces(content: &str) -> bool {
    let mut rest = content;

    while let Some(start) = rest.find("''") {
        rest = &rest[start + 2..];

        if rest.starts_with("\\\n") || rest.starts_with("\\n ") {
            return true;
        }

        // `'''` and `''$` are escapes, `''\x` escapes `x`
        let mut chars = rest.chars();
        match chars.next() {
            Some('\'' | '$') => {}
            Some('\\') => {
                chars.next();
            }
            _ => continue,
        }
        rest = chars.as_str();
    }

    false
}

pub(crate) fn rule(
    build_ctx: &crate::builder::BuildCtx,
    node: &rnix::SyntaxNode,
) -> Vec<crate::builder::Step> {
    let mut steps = Vec::new();

    let mut children = crate::children::Children::new(build_ctx, node);

    let child = children.get_next().unwrap();
    let child_token = child.clone().into_token().unwrap();
    let text = child_token.text();
    steps.push(crate::builder::Step::Format(child));

    if text == "\"" {
        while let Some(child) = children.get_next() {
            if build_ctx.vertical {
                steps.push(crate::builder::Step::FormatWider(child));
            } else {
                steps.push(crate::builder::Step::Format(child));
            }
        }
    } else {
        let elements: Vec<rnix::SyntaxElement> =
            children.get_remaining().to_vec();

        let mut interpolations = elements
            .iter()
            .filter(|e| e.kind() != rnix::SyntaxKind::TOKEN_STRING_CONTENT);

        let content: String = elements[0..elements.len() - 1]
            .iter()
            .map(|element| match element.kind() {
                rnix::SyntaxKind::TOKEN_STRING_CONTENT => {
                    element.as_token().unwrap().to_string()
                }
                _ => PLACEHOLDER.to_string(),
            })
            .collect();

        // The text of a string can contain the placeholder itself,
        // in which case the interpolations can't be told apart: keep as is
        if elements.iter().any(|element| {
            element.kind() == rnix::SyntaxKind::TOKEN_STRING_CONTENT
                && element.to_string().contains(PLACEHOLDER)
        }) {
            steps.extend(
                elements.iter().cloned().map(crate::builder::Step::Format),
            );
            return steps;
        }

        let lines: Vec<&str> = content.split('\n').collect();

        // Text right after the opening `''` is part of the first line, and Nix
        // strips the indentation of every line by the same amount, including
        // that one. Any indentation added here would show up after the `''`,
        // so keep the string as written
        //
        // The same goes for an escaped newline: Nix also strips the
        // indentation after it, which re-indenting the string would change
        let has_escaped_newline_before_spaces =
            has_escaped_newline_before_spaces(&content);
        if lines.len() > 1
            && (!is_spaces_only(lines[0]) || has_escaped_newline_before_spaces)
        {
            steps.extend(
                elements.iter().cloned().map(crate::builder::Step::Format),
            );
            return steps;
        }

        // IMPORTANT: Nix preserves trailing whitespace in multiline strings.
        // We must NOT trim trailing whitespace from content lines — it's
        // semantically significant. However, trim the last line IF it's
        // spaces-only (it's just formatting, not content). A tab is content:
        // Nix only treats spaces as indentation.
        // The first line, right after the opening `''`, is ignored by Nix
        // when it's spaces-only.
        let mut lines: Vec<String> = lines
            .iter()
            .enumerate()
            .map(|(i, line)| {
                let is_first_or_last = i == 0 || i == lines.len() - 1;
                if is_first_or_last && is_spaces_only(line) {
                    String::new()
                } else {
                    line.to_string()
                }
            })
            .collect();

        let mut indentation: usize = usize::MAX;
        for line in lines.iter() {
            // A line holding only spaces does not count, but one with a tab
            // does
            let line = line.trim_end_matches(' ');

            if !line.is_empty() {
                // Only count leading spaces, not tabs. Nix only strips spaces
                // from multiline strings.
                let leading_spaces = line.chars().count()
                    - line.trim_start_matches(' ').chars().count();
                indentation = usize::min(indentation, leading_spaces);
            }
        }
        // Without any content, Nix strips all the spaces of every line
        let has_content = indentation != usize::MAX;
        if !has_content {
            indentation = 0;
        }

        // Dedent everything as much as possible, then indent everything.
        //
        // A spaces-only line does not count for the indentation, but the
        // spaces it has beyond the indentation are part of the string,
        // so they must move with the other lines
        if lines.len() > 1 {
            let unit = string_content_indent_unit(build_ctx.config.indentation);

            lines = lines
                .iter()
                .map(|line| {
                    if !is_spaces_only(line) {
                        let dedented: String =
                            line.chars().skip(indentation).collect();
                        format!("{unit}{dedented}")
                    } else {
                        let extra = line.len().saturating_sub(indentation);
                        if extra == 0 || !has_content {
                            String::new()
                        } else {
                            format!("{unit}{}", " ".repeat(extra))
                        }
                    }
                })
                .collect();
        }

        for (index, line) in lines.iter().enumerate() {
            let portions: Vec<String> = line
                .split(PLACEHOLDER)
                .map(|portion| portion.to_string())
                .collect();

            if portions.len() == 1 {
                if !portions[0].is_empty() || index + 1 == lines.len() {
                    if lines.len() > 1 {
                        let content_pad = string_content_indent_unit(
                            build_ctx.config.indentation,
                        )
                        .repeat(build_ctx.indentation);
                        if !content_pad.is_empty() {
                            steps.push(crate::builder::Step::Token(
                                rnix::SyntaxKind::TOKEN_WHITESPACE,
                                content_pad,
                            ));
                        }
                    }
                    steps.push(crate::builder::Step::Token(
                        rnix::SyntaxKind::TOKEN_STRING_CONTENT,
                        portions[0].to_string(),
                    ));
                }
            } else {
                if lines.len() > 1 {
                    let content_pad = string_content_indent_unit(
                        build_ctx.config.indentation,
                    )
                    .repeat(build_ctx.indentation);
                    if !content_pad.is_empty() {
                        steps.push(crate::builder::Step::Token(
                            rnix::SyntaxKind::TOKEN_WHITESPACE,
                            content_pad,
                        ));
                    }
                }
                // Code inside `${}` hangs from the line that holds the `${`,
                // not from the indentation level of the whole string
                let unit_width = string_content_indent_unit(
                    build_ctx.config.indentation,
                )
                .len();
                let line_column = if lines.len() > 1 {
                    unit_width * build_ctx.indentation
                        + (line.len() - line.trim_start_matches(' ').len())
                } else {
                    0
                };
                let hang = usize::max(
                    1,
                    (line_column / unit_width)
                        .saturating_sub(build_ctx.indentation),
                );
                for (index, portion) in portions.iter().enumerate() {
                    steps.push(crate::builder::Step::Token(
                        rnix::SyntaxKind::TOKEN_STRING_CONTENT,
                        portion.to_string(),
                    ));

                    if index + 1 != portions.len() {
                        for _ in 0..hang {
                            steps.push(crate::builder::Step::Indent);
                        }
                        steps.push(crate::builder::Step::FormatWider(
                            interpolations.next().unwrap().clone(),
                        ));
                        for _ in 0..hang {
                            steps.push(crate::builder::Step::Dedent);
                        }
                    }
                }
            }

            if index + 1 < lines.len() {
                steps.push(crate::builder::Step::NewLine);
            }
        }

        for interpolation in interpolations {
            steps
                .push(crate::builder::Step::FormatWider(interpolation.clone()));
        }
    }

    steps
}
