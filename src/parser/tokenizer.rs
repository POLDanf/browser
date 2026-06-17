#[derive(Debug, PartialEq)]
pub enum Token{
    TagOpen(String),
    TagClose(String),
    Text(String), 
}

pub struct Tokenizer{
   input: Vec<char>,
   position: usize, 
}

impl Tokenizer{
    pub fn new(input: &str) -> Self{
        Tokenizer{
            input: input.chars().collect(),
            position: 0,
        }
    }
    pub fn next_token(&mut self) -> Option<Token>{
        if self.position >= self.input.len() {
            return None;
        }

        let current_char = self.input[self.position];

        if current_char == '<' {
            self.position += 1; 
            let mut tag_name = String::new();

            while self.position < self.input.len() && self.input[self.position] != '>' {
                if self.input[self.position] == '\n' || self.input[self.position] == '\t' || self.input[self.position] == ' '{
                    self.position += 1; 
                    continue; 
                }
                tag_name.push(self.input[self.position]);
                self.position += 1;
            }

            self.position += 1; 
            return Some(Token::TagOpen(tag_name));
        }

        let mut text_content = String::new();
        while self.position < self.input.len() && self.input[self.position] != '<' {
            if self.input[self.position] == '\n' || self.input[self.position] == '\t' || self.input[self.position] == ' '{
                self.position += 1; 
                continue;
            }
            text_content.push(self.input[self.position]);
            self.position += 1;
        }

        return Some(Token::Text(text_content)); 
    }
}