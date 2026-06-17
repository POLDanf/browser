pub mod tokenizer;
pub mod dom;

pub fn parse_html(html_content: &str){
    let mut tokenizer = tokenizer::Tokenizer::new(html_content);
    while let Some(token) = tokenizer.next_token(){
        println!("Token: {:?}", token);
    }    
}