pub(crate) fn has_newlines(string: &str) -> bool {
    string.chars().any(|c| c == '\n')
}

pub(crate) fn count_newlines(string: &str) -> usize {
    string.chars().filter(|c| *c == '\n').count()
}

fn trial_format(
    build_ctx: &crate::builder::BuildCtx,
    element: rnix::SyntaxElement,
) -> std::rc::Rc<String> {
    let mut build_ctx =
        crate::builder::BuildCtx { force_wide: false, ..build_ctx.clone() };

    let range = element.text_range();
    let key = crate::builder::TrialKey {
        start:       range.start().into(),
        end:         range.end().into(),
        kind:        element.kind() as u16,
        indentation: build_ctx.indentation,
        depth:       build_ctx.fitting_in_single_line_depth,
        column:      build_ctx.pos_old.column,
        out_column:  if build_ctx.config.max_width.is_some() {
            build_ctx.out_column
        } else {
            0
        },
        vertical:    build_ctx.vertical,
    };

    let cached = build_ctx.trial_cache.borrow().get(&key).cloned();
    match cached {
        Some(formatted) => formatted,
        None => {
            let formatted = std::rc::Rc::new(
                crate::builder::build(&mut build_ctx, element)
                    .unwrap()
                    .to_string(),
            );
            build_ctx.trial_cache.borrow_mut().insert(key, formatted.clone());
            formatted
        }
    }
}

pub(crate) fn second_through_penultimate_line_are_indented(
    build_ctx: &crate::builder::BuildCtx,
    element: rnix::SyntaxElement,
    if_leq_than_two_lines: bool,
) -> bool {
    let formatted = trial_format(build_ctx, element);

    let formatted_lines: Vec<&str> = formatted.split('\n').collect();

    if formatted_lines.len() <= 2 {
        return if_leq_than_two_lines;
    }

    let indent = build_ctx.indent_str();
    let lambda = format!("{}}}:", indent);
    let in_ = format!("{}in", indent);

    formatted_lines.iter().skip(1).rev().skip(1).all(|line| {
        line.is_empty()
            || line.starts_with(&lambda)
            || line.starts_with(&in_)
            || line
                .strip_prefix(&indent)
                .is_some_and(|rest| rest.starts_with(char::is_whitespace))
    })
}

/// Whether the last line of the element is a continuation at the same
/// indentation, like the last argument of a function application that
/// the layout put on a line of its own, instead of a closing bracket.
pub(crate) fn last_line_is_dedented_argument(
    build_ctx: &crate::builder::BuildCtx,
    element: rnix::SyntaxElement,
) -> bool {
    let formatted = trial_format(build_ctx, element);
    let indent = build_ctx.indent_str();

    match formatted.rsplit('\n').next().unwrap().strip_prefix(&indent) {
        Some(line) => {
            !line.is_empty()
                && !line.starts_with(char::is_whitespace)
                && !line.starts_with(['}', ']', ')', '\'', '"'])
        }
        None => false,
    }
}

/// The width in characters of the element formatted on a single line,
/// or `None` if it does not fit on a single line.
pub(crate) fn single_line_width(
    build_ctx: &crate::builder::BuildCtx,
    element: rnix::SyntaxElement,
) -> Option<usize> {
    if build_ctx.fitting_in_single_line_depth > 0 {
        return None;
    }

    let mut build_ctx = crate::builder::BuildCtx {
        force_wide: true,
        force_wide_success: true,
        fitting_in_single_line_depth: 1,
        vertical: false,
        ..build_ctx.clone()
    };

    let formatted = crate::builder::build(&mut build_ctx, element)?.to_string();

    if has_newlines(&formatted) {
        None
    } else {
        Some(formatted.chars().count())
    }
}

/// The width in characters of the first line of the element as it is
/// formatted in the current layout, with the `;` that follows it when
/// the element is a single line.
pub(crate) fn first_line_width(
    build_ctx: &crate::builder::BuildCtx,
    element: rnix::SyntaxElement,
) -> usize {
    let formatted = trial_format(build_ctx, element);

    match formatted.split_once('\n') {
        Some((first, _)) => first.chars().count(),
        None => formatted.chars().count() + 1,
    }
}

/// For an element that is formatted on several lines and "hangs" from the
/// current line (the first line ends with an opening bracket, the last line
/// starts with the closing bracket at the current indentation, and the
/// lines between are indented), the width in characters of its last line.
pub(crate) fn hanging_last_line_width(
    build_ctx: &crate::builder::BuildCtx,
    element: rnix::SyntaxElement,
) -> Option<usize> {
    if build_ctx.fitting_in_single_line_depth > 0 {
        return None;
    }

    let vertical =
        !crate::builder::fits_in_single_line(build_ctx, element.clone());
    let build_ctx = crate::builder::BuildCtx { vertical, ..build_ctx.clone() };
    let formatted = trial_format(&build_ctx, element);
    let indent = build_ctx.indent_str();

    let lines: Vec<&str> = formatted.split('\n').collect();
    if lines.len() < 3 || !lines[0].ends_with(['{', '[']) {
        return None;
    }

    let last = lines[lines.len() - 1];
    let closing = last.strip_prefix(&indent)?;
    if !closing.starts_with(['}', ']']) || !closing.ends_with(')') {
        return None;
    }

    let between_are_indented = lines[1..lines.len() - 1].iter().all(|line| {
        line.is_empty()
            || line
                .strip_prefix(&indent)
                .is_some_and(|rest| rest.starts_with(char::is_whitespace))
    });
    if !between_are_indented {
        return None;
    }

    Some(last.chars().count())
}

/// The width in characters of the indentation of the current line.
/// A tab counts as two characters, like one level of two spaces.
pub(crate) fn indentation_width(build_ctx: &crate::builder::BuildCtx) -> usize {
    let unit = match build_ctx.config.indentation {
        crate::config::Indentation::FourSpaces => 4,
        crate::config::Indentation::Tabs
        | crate::config::Indentation::TwoSpaces => 2,
    };
    unit * build_ctx.indentation
}
