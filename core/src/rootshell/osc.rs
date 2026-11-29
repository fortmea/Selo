// Derived from BariStore (MIT, https://github.com/barismd/BariStore).
//! What Selo asks of rootshell's terminal (Ghostty) by printing it: a
//! WebAssembly program can run no command, so `openurl` and notifications go
//! as escape sequences on standard output.
//!
//! * OSC 1337 `OpenURL` (iTerm2's; rootshell docs/remote-url-opening.md,
//!   TerminalView+SessionHost.swift `openProgramURL`): rootshell opens an
//!   http(s) link with iOS, in Safari, when Settings › Terminal › Open Links
//!   from Programs is on, rootshell is in front and the tab is shown; one a
//!   second at most. Other schemes are refused.
//! * OSC 777 `notify` (Ghostty's desktop notification): rootshell posts it,
//!   in the background too, when Settings › Notifications › Terminal
//!   Notifications is on (GhosttyApp.swift DESKTOP_NOTIFICATION).
//! * OSC 8: a link the terminal shows underlined; a long press opens it.
//! * SGR: bold, dim and colours, for lines short enough for the smallest
//!   iPhone upright (34 columns: rootshell's 13 pt font).

use std::io::Write;

/// `text` in a style the terminal shows (SGR): bold, dim or a colour.
pub fn style(code: &str, text: &str) -> String {
    format!("\x1b[{code}m{text}\x1b[0m")
}

pub const BOLD: &str = "1";
pub const DIM: &str = "2";
pub const GREEN: &str = "32";

/// A line on the terminal. Never panics (the tab may be gone).
pub fn say(text: &str) {
    let mut out = std::io::stdout();
    let _ = out.write_all(format!("{text}\n").as_bytes());
    let _ = out.flush();
}

/// Text that cannot end or split a sequence: no control characters, and
/// none of the separators the notification's fields are split at.
fn plain(text: &str) -> String {
    text.chars().filter(|c| !c.is_control()).map(|c| if c == ';' { ',' } else { c }).collect()
}

/// `text` broken into lines of at most `width` characters, at spaces when
/// it can; a word longer than a line is cut.
pub fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    for paragraph in text.split('\n') {
        let mut line = String::new();
        for word in paragraph.split_whitespace() {
            let mut word: Vec<char> = word.chars().collect();
            while word.len() > width {
                if !line.is_empty() {
                    lines.push(std::mem::take(&mut line));
                }
                lines.push(word.drain(..width).collect());
            }
            let word: String = word.into_iter().collect();
            let len = line.chars().count();
            if len > 0 && len + 1 + word.chars().count() > width {
                lines.push(std::mem::take(&mut line));
            }
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(&word);
        }
        lines.push(line);
    }
    lines
}

/// A notification with `title` and `body`.
pub fn notify(title: &str, body: &str) {
    say(&format!("\x1b]777;notify;{};{}\x07", plain(title), plain(body)));
}

#[cfg(test)]
mod tests {
    use super::wrap;

    #[test]
    fn lines_fit_the_terminal() {
        let long = "Type the code in Settings › Privacy & Security › Developer Mode › Pair with Selo, \
                    then come back here: io.github.fortmea.Selo.ABCDE12345-is-a-very-long-identifier-indeed";
        let lines = wrap(long, 34);
        assert!(lines.len() > 3);
        assert!(lines.iter().all(|l| l.chars().count() <= 34), "{lines:?}");
        assert_eq!(lines.join(" ").replace(' ', ""), long.replace(' ', ""));
    }

    #[test]
    fn paragraphs_and_empty_lines_stay() {
        assert_eq!(wrap("a\n\nb", 34), vec!["a", "", "b"]);
        assert_eq!(wrap("", 34), vec![""]);
    }

    #[test]
    fn sequences() {
        assert_eq!(super::plain("a;b\x07c\x1bd"), "a,bcd");
    }
}
