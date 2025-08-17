use reqwest::Client;

pub struct Exchanger {
    client: Client,
    base_url: String
}

#[derive(serde::Deserialize, Debug)]
struct APIExchangeResponse {
    conversion_result: f32
}

impl Exchanger {
    pub fn new(client: Client, base_url: String) -> Self {
        Self {
            client,
            base_url
        }   
    }

    pub async fn exchange(&self, from_curr: &String, to_curr: &String, amount: &f32) -> Result<f32, Box<dyn std::error::Error>> {
        // obtain exchanged amount through API call
        let url = format!("{}/pair/{}/{}/{}", self.base_url, from_curr.to_uppercase(), to_curr.to_uppercase(), amount);
        let response = self.client.get(&url).send().await?;
        let body: APIExchangeResponse = response.json().await?;
        return Ok(body.conversion_result)
    }
}