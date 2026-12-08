use crate::casino::text;

#[derive(Debug)]
pub enum BetAmount {
    Amount(i64),
    AllIn,
}

#[derive(Debug)]
pub struct BetConfiguration {
    amount: BetAmount,
    risk: f64,
}

impl BetConfiguration {
    pub fn new(amount: BetAmount, risk: u64) -> Result<Self, String> {
        if risk < 20 || risk > 99 {
            return Err(text::INVALID_RISK.to_string());
        }

        if let BetAmount::Amount(a) = amount && a <= 0 {
            return Err(text::MIN_BET_AMOUNT.to_string());
            
        }

        let risk = risk as f64 / 100.0;
        Ok(Self{amount, risk})
    }

    pub fn amount(&self) -> &BetAmount {&self.amount}
    pub fn risk(&self) -> f64 {self.risk}
}
