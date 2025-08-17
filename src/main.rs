mod list_currencies;
mod xchange_rate;

use reqwest::Client;
use std::env;
use dotenv::dotenv;
use list_currencies::CurrencyCache;
use xchange_rate::Exchanger;

#[tokio::main]
async fn main() {

    let args: Vec<String> = env::args().collect();

    if args.len() == 1 {
        println!("usage: xch <amount> <currency> to <currency>\ntype xch list to see supported currencies and their codes\ntype xch list <xyz> to see currency codes of countries starting with <xyz>");
        return;
    }

    // retrieve api key from .env file
    dotenv().ok();
    let api_key = match env::var("API_KEY") {
        Ok(key) => key,
        Err(err) => {
            eprintln!("error finding api key {}", err);
            return;
        }
    };
    // set base url for all api calls
    let base_url= format!("https://v6.exchangerate-api.com/v6/{}", api_key);

    // create client for api calls
    let client = Client::new();

    // list currencies/codes
    if &args[1].to_lowercase() == "list" {
        let mut currencylist = CurrencyCache::new();
        let search = match args.get(2).map(|s| s.to_lowercase()) {
            Some(s) => s,
            None => "all".to_string()
        };
        match currencylist.get_currency_list(base_url, search, client).await {
            Ok(map) => {
                for (key, val) in map.iter() {
                    println!("{}: {}", val, key);
                }
            },
            Err(e) => eprintln!("Error: {}", e),
        }
    }

    // get conversion rate and calculate
    else if &args[3].to_lowercase() == "to" && args.len() == 5{
        let amount: f32 = match args[1].parse::<f32>() {
            Ok(num) => num,
            Err(e) => {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
        };
        let from_curr = args[2].to_lowercase();
        let to_curr =  args[4].to_lowercase();
        
        let xchanger: Exchanger = Exchanger::new(client, base_url);

        match xchanger.exchange(&from_curr, &to_curr, &amount).await {
            Ok(exchanged_amount) => println!("{} {}", exchanged_amount, &to_curr.to_uppercase()),
            Err(e) => {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
        }
    }
}   