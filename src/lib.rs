// define a trait
pub trait Summary {
    fn summarize(&self) -> String;
}

pub struct NewsArticle {
    pub headline: String,
    pub author: String,
    pub content: String,
    pub location: String,
}

impl Summary for NewsArticle {
    fn summarize(&self) -> String{
        format!("{} by {} ({})", self.headline, self.author, self.location)
    }
}

pub struct Socialpost {
    pub username: String,
    pub content: String,
    pub reply: bool,
    pub repost: bool,
}

impl Summary for Socialpost { 
    fn summarize(&self) -> String{
        format!("{}: ({})", self.username, self.content)
    }
}