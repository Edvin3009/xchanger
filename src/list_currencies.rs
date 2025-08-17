use std::collections::HashMap;
use reqwest::Client;

pub struct CurrencyCache {
    currencies: HashMap<String, String>
}

#[derive(serde::Deserialize, Debug)]
struct APICodeResponse {
    supported_codes: Vec<(String, String)>
}

impl CurrencyCache {
    pub fn new() -> Self {
        Self {
            currencies: HashMap::new()
        }
    }

    pub async fn get_currency_list(&mut self, base_url: String, search: String, client: Client) -> Result<HashMap<String,String>, Box<dyn std::error::Error>> {
        if self.currencies.is_empty() {
            // obtain currency code list through API call
            let url = format!("{}/codes", base_url);
            let response = client.get(&url).send().await?;
            let body: APICodeResponse = response.json().await?;
            let map: HashMap<String, String> = body.supported_codes.into_iter().collect();
            self.currencies = map.clone();
        }
        if search == "all".to_string() {
            // if no specified search, return all currencies
            return Ok(self.currencies.clone())
        } else {
            // find all currencies starting with search string
            let mut submap: HashMap<String, String> = HashMap::new();
            for (key, val) in self.currencies.iter() {
                if val.to_lowercase().starts_with(&search) {
                    submap.insert(key.clone(), val.clone());
                }
            }
            return Ok(submap)
        }
    }
}