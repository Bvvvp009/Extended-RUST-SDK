/// Example 13: Deposits and Withdrawals
/// Demonstrates depositing USDC to and withdrawing from the exchange
use extended_sdk::prelude::*;
use rust_decimal::Decimal;

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();

    let api_key = std::env::var("EXTENDED_API_KEY")
        .or_else(|_| std::env::var("X10_API_KEY"))
        .expect("Set EXTENDED_API_KEY or X10_API_KEY in .env");

    let config = ExtendedClient::new(api_key).mainnet().build();
    let client = ExtendedClient::from_config(config).await?;

    println!("Deposits and withdrawals");

    if let Ok(balance) = client.account.get_balance().await {
        println!(
            "Balance ${}, available for withdrawal ${}",
            balance.usdc_balance, balance.available_balance
        );
    } else {
        println!("Could not fetch balance");
    }

    println!("Deposit/withdrawal address and transaction APIs not yet implemented");
    let withdrawal_amount = Decimal::new(100, 0);
    let withdrawal_address = "0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb5";
    println!("Example: Withdraw ${} to {}", withdrawal_amount, withdrawal_address);

    Ok(())
}
