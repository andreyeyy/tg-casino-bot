use crate::casino::text;

#[derive(Debug)]
pub struct BetConfiguration {
    amount: i64,
    risk: f64,
}

impl BetConfiguration {
    pub fn new(amount: i64, risk: u64) -> Result<Self, String> {
        if amount <= 0 {
            Err(text::MIN_BET_AMOUNT.to_string())
        }
        else if risk < 20 || risk > 99 {
            Err(text::INVALID_RISK.to_string())
        }
        else {
            let risk = risk as f64 / 100.0;
            Ok(Self{amount, risk})
        }
    }
    pub fn amount(&self) -> i64 {self.amount}
    pub fn risk(&self) -> f64 {self.risk}
}
