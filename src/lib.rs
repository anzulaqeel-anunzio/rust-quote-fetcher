// Developed for Anunzio International by Anzul Aqeel. Contact +971545822608 or +971585515742. Linkedin Profile: linkedin.com/in/anzulaqeel

/*
 * Developed for Anunzio International by Anzul Aqeel
 * Contact +971545822608 or +971585515742
 */

use serde::Deserialize;
use std::error::Error;

#[derive(Deserialize, Debug)]
pub struct Quote {
    pub q: String, // Quote text
    pub a: String, // Author
    pub h: String, // HTML representation
}

pub struct QuoteClient {
    client: reqwest::Client,
    base_url: String,
}

impl QuoteClient {
    pub fn new() -> Self {
        QuoteClient {
            client: reqwest::Client::new(),
            base_url: "https://zenquotes.io/api".to_string(),
        }
    }

    pub async fn get_random_quote(&self) -> Result<Quote, Box<dyn Error>> {
        let url = format!("{}/random", self.base_url);
        let quotes: Vec<Quote> = self.client.get(&url).send().await?.json().await?;
        
        if let Some(quote) = quotes.into_iter().next() {
            Ok(quote)
        } else {
            Err("No quote found".into())
        }
    }

    pub async fn get_today_quote(&self) -> Result<Quote, Box<dyn Error>> {
        let url = format!("{}/today", self.base_url);
        let quotes: Vec<Quote> = self.client.get(&url).send().await?.json().await?;

        if let Some(quote) = quotes.into_iter().next() {
            Ok(quote)
        } else {
            Err("No quote found".into())
        }
    }
}

// Developed for Anunzio International by Anzul Aqeel. Contact +971545822608 or +971585515742. Linkedin Profile: linkedin.com/in/anzulaqeel
