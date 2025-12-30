// Developed for Anunzio International by Anzul Aqeel. Contact +971545822608 or +971585515742. Linkedin Profile: linkedin.com/in/anzulaqeel

/*
 * Developed for Anunzio International by Anzul Aqeel
 * Contact +971545822608 or +971585515742
 */

use quote_fetcher::QuoteClient;

#[tokio::main]
async fn main() {
    let client = QuoteClient::new();

    println!("Fetching a random quote...");
    match client.get_random_quote().await {
        Ok(quote) => {
            println!("\n\"{}\"", quote.q);
            println!("   - {}\n", quote.a);
        }
        Err(e) => eprintln!("Error fetching random quote: {}", e),
    }

    println!("Fetching Quote of the Day...");
    match client.get_today_quote().await {
        Ok(quote) => {
            println!("\n\"{}\"", quote.q);
            println!("   - {}\n", quote.a);
        }
        Err(e) => eprintln!("Error fetching today's quote: {}", e),
    }
}

// Developed for Anunzio International by Anzul Aqeel. Contact +971545822608 or +971585515742. Linkedin Profile: linkedin.com/in/anzulaqeel
