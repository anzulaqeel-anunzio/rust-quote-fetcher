# Quote of the Day Wrapper (Rust)

A Rust library to fetch inspiring quotes from the [ZenQuotes API](https://zenquotes.io).

## Features

-   **Random Quote**: Get a random inspiring quote.
-   **Today's Quote**: Fetch the "Quote of the Day".
-   **Async/Await**: Built on `reqwest` and `tokio`.
-   **Typed Structs**: Strongly typed quote objects.

## Installation

Add this to your `Cargo.toml`:

```toml
[dependencies]
quote-fetcher = { path = "path/to/repo" }
reqwest = { version = "0.11", features = ["json"] }
tokio = { version = "1", features = ["full"] }
```

## Usage

```rust
use quote_fetcher::QuoteClient;

#[tokio::main]
async fn main() {
    let client = QuoteClient::new();

    match client.get_random_quote().await {
        Ok(quote) => println!("\"{}\" - {}", quote.q, quote.a),
        Err(e) => eprintln!("Error: {}", e),
    }
}
```

## Contact

Developed for Anunzio International by Anzul Aqeel.
Contact +971545822608 or +971585515742.

## License

MIT


---
### 🔗 Part of the "Ultimate Utility Toolkit"
This tool is part of the **[Anunzio International Utility Toolkit](https://github.com/anzulaqeel-anunzio/ultimate-utility-toolkit)**.
Check out the full collection of **180+ developer tools, scripts, and templates** in the master repository.

Developed for Anunzio International by Anzul Aqeel.
