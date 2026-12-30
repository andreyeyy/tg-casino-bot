use crate::casino::text;

#[derive(Debug)]
pub enum BetAmount {
    Amount(i64),
    AllIn,
    Half,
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

    pub fn parse(args: &str) -> Result<Self, String> {
        let parts: Vec<&str> = args.split_whitespace().collect();

        if parts.len() != 2 {
            return Err(text::BET_USAGE.to_string());
        }

        let risk: u64 = parts[1].parse().map_err(|_e| text::BET_USAGE.to_string())?;

        if parts[0] == "all" {
            return BetConfiguration::new(BetAmount::AllIn, risk);
        }
        if parts[0] == "half" {
            return BetConfiguration::new(BetAmount::Half, risk);
        }

        let amount: i64 = parts[0].parse().map_err(|_e| text::BET_USAGE.to_string())?;

        Self::new(BetAmount::Amount(amount), risk)
    }

    pub fn all(risk: &str) -> Result<Self, String> {
        let risk: u64 = risk.parse().map_err(|_e| text::ALL_USAGE.to_string())?;
        Self::new(BetAmount::AllIn, risk)
    }

    pub fn half(risk: &str) -> Result<Self, String> {
        let risk: u64 = risk.parse().map_err(|_e| text::HALF_USAGE.to_string())?;
        Self::new(BetAmount::Half, risk)
    }

    pub fn amount(&self) -> &BetAmount {&self.amount}
    pub fn risk(&self) -> f64 {self.risk}
}
