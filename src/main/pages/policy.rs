// The Content-Security-Policy of Wren's pages. A page can call the app
// (`wren.invoke`), so a script injected into it, as through a title shown
// unescaped, would act with the app's rights. The policy runs only the
// scripts of the page's own files, and keeps its images, fonts and
// connections to its own origin.
//
// It names no `default-src` or `object-src`: `<wren-view>` and the marks
// that Chromium's bubbles hang off are plugin elements, which a policy that
// forbids plugins leaves empty. Styles may be inline, as Motion adds a
// `<style>` for an element that leaves while the others close up.

use wren::SchemeResponse;

use super::Source;

const HEADER: &str = "Content-Security-Policy";

/// The policy of the pages `source` serves. Vite's dev server adds an inline
/// script to each page, for React's live updates, and its client connects to
/// the server for the rest.
pub fn of(source: &Source) -> String {
    let (scripts, connections) = match source {
        Source::Embedded => ("'self'".to_owned(), "'self'".to_owned()),
        #[cfg(debug_assertions)]
        Source::DevServer { url: server, .. } => {
            let socket = server.replacen("http", "ws", 1);
            (
                "'self' 'unsafe-inline'".to_owned(),
                format!("'self' {server} {socket}"),
            )
        }
    };
    [
        format!("script-src {scripts}"),
        "style-src 'self' 'unsafe-inline'".to_owned(),
        "img-src 'self' data:".to_owned(),
        "font-src 'self' data:".to_owned(),
        format!("connect-src {connections}"),
        "base-uri 'none'".to_owned(),
        "form-action 'none'".to_owned(),
        "frame-ancestors 'none'".to_owned(),
    ]
    .join("; ")
}

/// Gives `response` `policy`, if it is a page: the header means nothing to
/// a script, a style sheet or an image.
pub fn apply(response: &mut SchemeResponse, policy: &str) {
    let SchemeResponse::Data { headers, .. } = response else {
        return;
    };
    let is_page = headers.iter().any(|(name, value)| {
        name.eq_ignore_ascii_case("content-type") && value.starts_with("text/html")
    });
    if is_page {
        headers.push((HEADER.to_owned(), policy.to_owned()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page() -> SchemeResponse {
        SchemeResponse::data("<!doctype html>", "text/html; charset=utf-8")
    }

    fn policy_of(response: &SchemeResponse) -> Option<&str> {
        let SchemeResponse::Data { headers, .. } = response else {
            return None;
        };
        headers
            .iter()
            .find(|(name, _)| name == HEADER)
            .map(|(_, value)| value.as_str())
    }

    #[test]
    fn a_page_gets_the_policy() {
        let mut response = page();
        apply(&mut response, "script-src 'self'");
        assert_eq!(policy_of(&response), Some("script-src 'self'"));
    }

    #[test]
    fn a_script_does_not() {
        let mut response = SchemeResponse::data("", "text/javascript; charset=utf-8");
        apply(&mut response, "script-src 'self'");
        assert_eq!(policy_of(&response), None);
    }

    #[test]
    fn a_built_page_runs_only_its_own_scripts_and_keeps_plugins() {
        let policy = of(&Source::Embedded);
        assert!(policy.contains("script-src 'self';"));
        assert!(!policy.contains("unsafe-eval"));
        assert!(!policy.contains("default-src"));
        assert!(!policy.contains("object-src"));
    }
}
