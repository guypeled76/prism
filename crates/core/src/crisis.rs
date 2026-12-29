//! A check on free text that no model can switch off. It errs towards showing
//! help, which costs little.

const PHRASES: [&str; 12] = [
    "kill myself", "killing myself", "suicide", "suicidal", "end my life", "want to die",
    "wish i was dead", "wish i were dead", "hurt myself", "harm myself", "self harm", "self-harm",
];

pub fn found(text: &str) -> bool {
    let text = text.to_lowercase();
    PHRASES.iter().any(|phrase| text.contains(phrase))
}

#[cfg(test)]
mod tests {
    #[test]
    fn finds_phrases() {
        assert!(super::found("Some days I want to DIE"));
        assert!(!super::found("finish the essay deadline"));
    }
}
