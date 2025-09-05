use aggregator::{Socialpost, Summary};

fn main() {
    // println!("Hello, world!");
    let post = Socialpost {
        username: String::from("Sam281006"),
        content: String::from("I am a Dentist"),
        reply: false,
        repost: false,
    };

    println!("1 post by: {}", post.summarize());
}
