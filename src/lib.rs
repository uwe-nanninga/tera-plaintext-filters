//! Filters for the [Tera](https://github.com/Keats/tera) engine, useful for ascii-text file generation.
//!
//! To generate a Markdown-Table like this:
//! ```markdown
//!| No |      *Name*        |  Score |
//!|----|--------------------|--------|
//!| 1. |      Charly        |   3000 |
//!| 2. |     Alexander      |    800 |
//!| 3. |     Josephine      |    760 |
//!```
//!
//! A Tera-template could look like:
//! ```markdown
//! | No |       *Name*       |  Score |
//! |----|--------------------|--------|
//! {% for member in team | slice(end=10) %}
//! | {{ loop.index ~ '.' | left_align(length=4) }} | {{
//!     member.name | center(length=20) }} | {{
//!     member.score | right_align(length=10) }} |
//! {% endfor %}
//! ```
//!
use tera::{value::ValueKind, Error, Kwargs, State, TeraResult, Value};

/// Right-aligns the token to a given length.   
///
/// # Usage in Tera-Templates
/// `{{ name | right_align(length=20) }}`
///
/// # Example
///
/// ```
/// use tera::{Context, Tera};
/// use tera_plaintext_filters::right_align;
///
/// let mut ctx = Context::new();
/// ctx.insert("i", "some text");
///
/// let mut tera = Tera::default();
/// tera.register_filter("right_align", right_align);
///
/// let i = "{{ i | right_align(length=20) }}";
/// let rendered = tera.render_str(i, &ctx, false).unwrap();
/// assert_eq!(rendered, "           some text");
/// ```
pub fn right_align(value: &Value, kwargs: Kwargs, _: &State) -> TeraResult<String> {
    let (text, len) = eval_value(value, &kwargs)?;
    Ok(format!("{text:>len$}"))
}

/// Left-aligns the token to a given length.
///
/// # Usage in Tera-Templates
/// `{{ name | left_align(length=20) }}`
///
/// # Example
///
/// ```
/// use tera::{Context, Tera};
/// use tera_plaintext_filters::left_align;
///
/// let mut ctx = Context::new();
/// ctx.insert("i", "some text");
///
/// let mut tera = Tera::default();
/// tera.register_filter("left_align", left_align);
///
/// let i = "{{ i | left_align(length=20) }}";
/// let rendered = tera.render_str(i, &ctx, false).unwrap();
/// assert_eq!(rendered, "some text           ");
/// ```
pub fn left_align(value: &Value, kwargs: Kwargs, _: &State) -> TeraResult<String> {
    let (text, len) = eval_value(value, &kwargs)?;
    Ok(format!("{text:len$}"))
}

/// Centers the token to a given length.   
///
/// # Usage in Tera-Templates
/// `{{ name | center(length=20) }}`
///
/// # Example
///
/// ```
/// use tera::{Context, Tera};
/// use tera_plaintext_filters::center;
///
/// let mut ctx = Context::new();
/// ctx.insert("i", "some text");
///
/// let mut tera = Tera::default();
/// tera.register_filter("center", center);
///
/// let i = "{{ i | center(length=20) }}";
/// let rendered = tera.render_str(i, &ctx, false).unwrap();
/// assert_eq!(rendered, "     some text      ");
/// ```
pub fn center(value: &Value, kwargs: Kwargs, _: &State) -> TeraResult<String> {
    let (text, len) = eval_value(value, &kwargs)?;
    Ok(format!("{text:^len$}"))
}

fn eval_value(value: &Value, kwargs: &Kwargs) -> TeraResult<(String, usize)> {
    if matches!(
        value.kind(),
        ValueKind::Map | ValueKind::Array | ValueKind::Bytes
    ) {
        return Err(Error::message(format!(
            "expected a text or number but got `{}`",
            value.name()
        )));
    }
    let len = kwargs.must_get::<usize>("length")?;
    let text = match value.as_str() {
        Some(s) => s.to_string(),
        None if value.is_none() || value.is_undefined() => String::new(),
        None => value.to_string(),
    };
    Ok((text, len))
}

#[cfg(test)]
mod should {
    use super::*;
    use std::collections::HashMap;
    use tera::Context;

    #[test]
    fn check_alignment() {
        let ctx = Context::new();
        let state = State::new(&ctx);
        let v = Value::from("Shorttext");

        let r = center(&v, Kwargs::default(), &state);
        assert!(r.is_err());

        let kwargs = Kwargs::from([("length", 20.into())]);

        let r = center(&v, kwargs.clone(), &state).unwrap();
        assert_eq!(r, "     Shorttext      ");
        let r = left_align(&v, kwargs.clone(), &state).unwrap();
        assert_eq!(r, "Shorttext           ");
        let r = right_align(&v, kwargs, &state).unwrap();
        assert_eq!(r, "           Shorttext");
    }

    #[test]
    fn check_input() {
        let ctx = Context::new();
        let state = State::new(&ctx);
        let kwargs = Kwargs::from([("length", 20.into())]);

        let v = Value::from("12.23");
        let r = center(&v, kwargs.clone(), &state).unwrap();
        assert_eq!(r, "       12.23        ");

        let v = Value::from(12.23);
        let r = center(&v, kwargs.clone(), &state).unwrap();
        assert_eq!(r, "       12.23        ");

        let r = center(&Value::none(), kwargs.clone(), &state).unwrap();
        assert_eq!(r, "                    ");

        let map = Value::from(HashMap::from([
            ("a", Value::from("notice")),
            ("b", Value::from(124.0)),
        ]));
        assert!(center(&map, kwargs.clone(), &state).is_err());

        let arr = Value::from(vec!["notice", "the", "trailing", "comma -->"]);
        assert!(center(&arr, kwargs, &state).is_err());
    }
}
