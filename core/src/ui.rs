//! The installer's terminal: lines that fit rootshell's 34 columns on the
//! smallest device upright, questions read from the keyboard.

use std::io::BufRead;

use selo_core::rootshell::osc::{say, style, BOLD, DIM};

/// Columns rootshell shows on the smallest device upright (13 pt).
pub const WIDTH: usize = 34;

/// `text` broken into lines of at most `WIDTH` characters, at spaces when
/// it can; a word longer than a line is cut.
pub fn wrap(text: &str) -> Vec<String> {
    let mut lines = Vec::new();
    for paragraph in text.split('\n') {
        let mut line = String::new();
        for word in paragraph.split_whitespace() {
            let mut word: Vec<char> = word.chars().collect();
            while word.len() > WIDTH {
                if !line.is_empty() {
                    lines.push(std::mem::take(&mut line));
                }
                lines.push(word.drain(..WIDTH).collect());
            }
            let word: String = word.into_iter().collect();
            let len = line.chars().count();
            if len > 0 && len + 1 + word.chars().count() > WIDTH {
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

/// Text on as many lines as it needs.
pub fn text(text: &str) {
    for line in wrap(text) {
        say(&line);
    }
}

/// The start of a step of the run.
pub fn step(text: &str) {
    for line in wrap(text) {
        say(&style(BOLD, &line));
    }
}

/// A quieter line (details, hints).
pub fn hint(text: &str) {
    for line in wrap(text) {
        say(&style(DIM, &line));
    }
}

/// A line typed by the user; None when the keyboard is gone.
fn read_line() -> Option<String> {
    let mut line = String::new();
    match std::io::stdin().lock().read_line(&mut line) {
        Ok(0) | Err(_) => None,
        Ok(_) => Some(line.trim().to_string()),
    }
}

/// Asks `prompt` until something is typed.
pub fn ask(prompt: &str) -> Option<String> {
    loop {
        text(prompt);
        let answer = read_line()?;
        if !answer.is_empty() {
            return Some(answer);
        }
    }
}

/// Asks for a secret: rootshell shows what is typed, so its line is erased
/// as soon as it is read (cursor up one line, line cleared).
pub fn ask_secret(prompt: &str) -> Option<String> {
    let answer = ask(prompt);
    say("\x1b[1A\x1b[2K");
    answer
}

/// The option `answer` picks: its number, counted from 1.
pub fn parse_choice(answer: &str, count: usize) -> Option<usize> {
    answer.trim().parse::<usize>().ok().filter(|n| (1..=count).contains(n)).map(|n| n - 1)
}

/// Numbered options; returns the index picked, None when the keyboard is
/// gone. Asks again after an answer that is not one of the numbers.
pub fn choose(question: &str, options: &[String]) -> Option<usize> {
    text(question);
    for (i, option) in options.iter().enumerate() {
        text(&format!("{}. {option}", i + 1));
    }
    loop {
        if let Some(index) = parse_choice(&ask("Number:")?, options.len()) {
            return Some(index);
        }
        hint(&format!("Type a number from 1 to {}.", options.len()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_fit_the_terminal() {
        let long = "Type the code in Settings › Privacy & Security › Developer Mode › Pair with Selo, \
                    then come back here: io.github.fortmea.Selo.ABCDE12345-is-a-very-long-identifier-indeed";
        let lines = wrap(long);
        assert!(lines.len() > 3);
        assert!(lines.iter().all(|l| l.chars().count() <= WIDTH), "{lines:?}");
        assert_eq!(lines.join(" ").replace(' ', ""), long.replace(' ', ""));
    }

    #[test]
    fn paragraphs_and_empty_lines_stay() {
        assert_eq!(wrap("a\n\nb"), vec!["a", "", "b"]);
        assert_eq!(wrap(""), vec![""]);
    }

    #[test]
    fn choices_are_numbers_in_range() {
        assert_eq!(parse_choice("1", 3), Some(0));
        assert_eq!(parse_choice(" 3 ", 3), Some(2));
        assert_eq!(parse_choice("0", 3), None);
        assert_eq!(parse_choice("4", 3), None);
        assert_eq!(parse_choice("two", 3), None);
    }
}
