// This file is part of helpers4.
// Copyright (C) 2025 baxyz
// SPDX-License-Identifier: LGPL-3.0-or-later

/// The scheme of `url` as a browser reads it: the spaces and control characters around the
/// address are dropped first, and the tabs and line breaks anywhere in it.
fn browser_scheme(url: &str) -> Option<String> {
    let cleaned: String = url
        .trim_matches(|c: char| c <= ' ')
        .chars()
        .filter(|c| !matches!(c, '\t' | '\n' | '\r'))
        .collect();
    let (scheme, _) = cleaned.split_once(':')?;
    let is_scheme = scheme.starts_with(|c: char| c.is_ascii_alphabetic())
        && scheme
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'));
    is_scheme.then(|| scheme.to_ascii_lowercase())
}

/// Whether an untrusted link may be followed: its scheme is one of `schemes`, or it has none (a
/// path, a query or an anchor, which stays on the scheme of the page).
///
/// The scheme is read as a browser reads it, not as [`Url::parse`](super::Url::parse) does:
/// `"java\tscript:alert(1)"` is no valid URL, but a browser runs it. Only the scheme is judged, not
/// where the link goes: `//example.com` and `https://example.com` are both safe to open.
///
/// # Arguments
///
/// - `url` - The link, as written in the untrusted source.
/// - `schemes` - The schemes to accept, in lower case and without the colon. `["http", "https",
///   "mailto", "tel"]` suits the links of a document.
///
/// # Returns
///
/// `true` if the link has an accepted scheme or none. `localhost:3000` has the scheme
/// `localhost`, for a browser too.
///
/// # Examples
///
/// ```
/// use helpers4::url::is_safe;
///
/// let schemes = ["http", "https", "mailto"];
/// assert!(is_safe("https://example.com", &schemes));
/// assert!(is_safe("/about?tab=1#team", &schemes));
/// assert!(!is_safe("javascript:alert(1)", &schemes));
/// assert!(!is_safe(" java\nscript:alert(1)", &schemes));
/// ```
#[must_use]
pub fn is_safe(url: &str, schemes: &[&str]) -> bool {
    browser_scheme(url).is_none_or(|scheme| schemes.contains(&scheme.as_str()))
}

#[cfg(test)]
#[path = "is_safe.test.rs"]
mod tests;

#[cfg(test)]
#[path = "is_safe.spec.rs"]
mod spec;
