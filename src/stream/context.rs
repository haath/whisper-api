/// The length of the text that is kept, in characters.
///
/// The server's prompt can't contain timestamps, and seeing a lot of text without them makes the
/// model stop producing them. Without timestamps, a window becomes a single segment.
const MAX_TEXT_LENGTH: usize = 50;

/// The prompt of a window: the prompt of the original request, and the end of the text before the
/// window, which helps the model to continue it consistently.
#[derive(Debug, Clone)]
pub struct Context
{
    prompt: String,
    text: String,
}

impl Context
{
    pub fn new(prompt: Option<String>) -> Self
    {
        Self {
            prompt: prompt.unwrap_or_default(),
            text: String::new(),
        }
    }

    pub fn push(&mut self, text: &str)
    {
        self.text.push_str(text);
        self.text = last_words(&self.text).to_owned();
    }

    pub fn to_prompt(&self) -> Option<String>
    {
        let prompt = format!("{}{}", self.prompt, self.text);

        (!prompt.is_empty()).then_some(prompt)
    }
}

/// The end of the text, without the word that is cut off by the limit. Languages that don't
/// separate words with spaces are cut anywhere.
fn last_words(text: &str) -> &str
{
    let Some((start, _)) = text.char_indices().nth_back(MAX_TEXT_LENGTH)
    else
    {
        return text;
    };
    let end = &text[start..];

    end.find(' ').map_or(end, |space| &end[space..])
}

#[cfg(test)]
mod tests
{
    use super::*;

    #[test]
    fn starts_with_the_prompt()
    {
        let mut context = Context::new(Some("Kennedy".to_owned()));
        assert_eq!(context.to_prompt().as_deref(), Some("Kennedy"));

        context.push(" Ask not");
        assert_eq!(context.to_prompt().as_deref(), Some("Kennedy Ask not"));
        assert_eq!(Context::new(None).to_prompt(), None);
    }

    #[test]
    fn keeps_the_prompt_and_the_last_words_of_long_text()
    {
        let mut context = Context::new(Some("Kennedy".to_owned()));
        context.push(" and so, my fellow Americans, ask not");
        context.push(" what your country can do for you");

        assert_eq!(
            context.to_prompt().as_deref(),
            Some("Kennedy ask not what your country can do for you")
        );
    }

    #[test]
    fn shortens_text_without_spaces()
    {
        let mut context = Context::new(None);
        context.push(&"猫".repeat(200));

        assert_eq!(context.to_prompt(), Some("猫".repeat(MAX_TEXT_LENGTH + 1)));
    }
}
