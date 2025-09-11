use dotenv::dotenv;
use mysql::*;
use mysql::prelude::*;
use reqwest::Client;
use serde_json::Value;
use std::env;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenv().ok();

    // Load ENV
    let rpc_url = env::var("RPC_URL").expect("RPC_URL not set");
    let db_url = format!(
        "mysql://{}:{}@{}:{}/{}",
        env::var("MYSQL_USER").unwrap(),
        env::var("MYSQL_PASSWORD").unwrap(),
        env::var("MYSQL_HOST").unwrap(),
        env::var("MYSQL_PORT").unwrap(),
        env::var("MYSQL_DB").unwrap(),
    );

    // Connect MySQL
    let pool = Pool::new(db_url)?;
    let mut conn = pool.get_conn()?;

    // Create client for Polygon RPC
    let client = Client::new();

    // Get latest block number
    let body = serde_json::json!({
        "jsonrpc": "2.0",
        "method": "eth_blockNumber",
        "params": [],
        "id": 1
    });
    let resp: Value = client.post(&rpc_url).json(&body).send().await?.json().await?;
    let latest_block_hex = resp["result"].as_str().unwrap();
    let latest_block: u64 = u64::from_str_radix(&latest_block_hex[2..], 16).unwrap();
    println!("Latest block: {}", latest_block);

    // Fetch one block with transactions
    let block_body = serde_json::json!({
        "jsonrpc": "2.0",
        "method": "eth_getBlockByNumber",
        "params": [format!("0x{:x}", latest_block), true],
        "id": 2
    });
    let block_resp: Value = client.post(&rpc_url).json(&block_body).send().await?.json().await?;
    let block = &block_resp["result"];

    // Insert into DB
    let block_number: u64 = u64::from_str_radix(&block["number"].as_str().unwrap()[2..], 16).unwrap();
    let block_hash = block["hash"].as_str().unwrap();
    let parent_hash = block["parentHash"].as_str().unwrap();
    let timestamp: u64 = u64::from_str_radix(&block["timestamp"].as_str().unwrap()[2..], 16).unwrap();
    let txs = block["transactions"].as_array().unwrap();

    conn.exec_drop(
        r"INSERT INTO blocks (number, hash, parent_hash, timestamp, tx_count)
          VALUES (:number, :hash, :parent_hash, :timestamp, :tx_count)
          ON DUPLICATE KEY UPDATE hash=:hash",
        params! {
            "number" => block_number,
            "hash" => block_hash,
            "parent_hash" => parent_hash,
            "timestamp" => timestamp,
            "tx_count" => txs.len() as i32,
        },
    )?;

    for tx in txs {
        let hash = tx["hash"].as_str().unwrap();
        let from_addr = tx["from"].as_str().unwrap_or("");
        let to_addr = tx["to"].as_str().unwrap_or("");
        let value = tx["value"].as_str().unwrap_or("0");
        let nonce = u64::from_str_radix(&tx["nonce"].as_str().unwrap()[2..], 16).unwrap();
        let gas = u64::from_str_radix(&tx["gas"].as_str().unwrap()[2..], 16).unwrap();
        let input = tx["input"].as_str().unwrap_or("");

        conn.exec_drop(
            r"INSERT INTO transactions (hash, block_number, from_address, to_address, value, nonce, gas, input)
              VALUES (:hash, :block_number, :from, :to, :value, :nonce, :gas, :input)
              ON DUPLICATE KEY UPDATE from_address=:from",
            params! {
                "hash" => hash,
                "block_number" => block_number,
                "from" => from_addr,
                "to" => to_addr,
                "value" => value,
                "nonce" => nonce,
                "gas" => gas,
                "input" => input,
            },
        )?;
    }

    println!("Block {} and {} txs indexed.", block_number, txs.len());
    Ok(())
}

