use serde::{Deserialize, Serialize};

use crate::casino::text::format_money;
use crate::time::display_time;


const BASE_GAIN_MIN: i64 = 40;
const BASE_GAIN_MAX: i64 = 73;

#[derive(Debug, Serialize, Deserialize)]
pub enum GainTier {
    Normal,
    MegaGain,
    GalacticGain,
}

pub struct GainReward {
    pub amount: i64,
    pub message: String,
}

impl Default for GainTier {
    fn default() -> Self {Self::Normal}
}

impl GainTier {
    pub fn random() -> Self {
        let random: f64 = rand::random();

        if random < 0.005 {
            GainTier::GalacticGain
        }
        else if random < 0.03 {
            GainTier::MegaGain
        }
        else {
            GainTier::Normal
        }
    }

    pub fn reward(&self) -> GainReward {

        let multiplier = match self {
            GainTier::Normal => 1,
            GainTier::MegaGain => 11,
            GainTier::GalacticGain=> 50,
        };

        let amount = rand::random_range(BASE_GAIN_MIN*multiplier..BASE_GAIN_MAX*multiplier);

        let message = match self {
            GainTier::Normal => format!("🟩 Начислено {}!", format_money(amount)),
            GainTier::MegaGain=> format!("🟩🟩🟩 МЕГА НАЧИСЛЕНИЕ {}!!!", format_money(amount)),
            GainTier::GalacticGain=> format!("🌌🌌🌌🌌🌌🌌🌌\nГАЛАКТИЧЕСКОЕ НАЧИСЛЕНИЕ {}!!!!!\n🌌🌌🌌🌌🌌🌌🌌", format_money(amount)),
        };

        GainReward {amount, message}
    }

    pub fn timeout_seconds(&self) -> u64 {
        let range_hours = match self {
            GainTier::Normal => 6..8,
            GainTier::MegaGain => 10..12,
            GainTier::GalacticGain => 24..36,
        };

        rand::random_range(range_hours.start * 3600..range_hours.end * 3600)
    }

    pub fn wait_message(&self, seconds_left: u64) -> String {
        let next_gain_time = display_time(seconds_left);

        match self {
            GainTier::Normal => format!("⏳ Следующее начисление через {}", next_gain_time),
            GainTier::MegaGain=> format!("⏳ Следующее 🟩МЕГА🟩 начисление через {}", next_gain_time),
            GainTier::GalacticGain=> format!("⏳ Следующее 🌌ГАЛАКТИЧЕСКОЕ🌌 начисление через {}", next_gain_time),
        }
    }
}




#[cfg(test)]
mod tests {
    use super::*;
    const N_GAINS: usize = 1_000_000;

    fn old_gain_amount() -> i64 {
        let mut rng = rand::rng();

        let x: f64 = -10.0 * rand::random::<f64>().ln();
        let amount = 50 + (5.0 * x) as i64;
        return amount;
    }

    #[test]
    fn average_old_gain_amount() {

        let mut total_amount = 0;

        for i in 0..N_GAINS{
            total_amount += old_gain_amount();
        }

        let average_gain = total_amount as f64 / N_GAINS as f64;
        let average_timeout_seconds: f64 = ((7.0 + 10.0) / 2.0) * 3600.0;
        let average_n_gains_per_day = 24.0*3600.0 / average_timeout_seconds;

        println!("Average gain amount: {:.2}", average_gain);
        println!("Average gain timeout: {:.2} hours", average_timeout_seconds as f64 / 3600.0);
        println!("Average number of gains per day: {:.2}", average_n_gains_per_day);
        println!("Average gain amount per day: {:.2}", average_n_gains_per_day * average_gain as f64);
    }

    #[test]
    fn average_new_gain_amount() {
        let mut total_amount = 0;
        let mut total_timeout_seconds = 0;

        for i in 0..N_GAINS{
            let tier = GainTier::random();

            total_amount += tier.reward().amount;
            total_timeout_seconds += tier.timeout_seconds();
        }

        let average_gain = total_amount as f64 / N_GAINS as f64;
        let average_timeout_seconds: f64 = total_timeout_seconds as f64 / N_GAINS as f64;
        let average_n_gains_per_day = 24.0*3600.0 / average_timeout_seconds;

        println!("Average gain: {:.2}", average_gain);
        println!("Average gain timeout: {:.2} hours", average_timeout_seconds as f64 / 3600.0);
        println!("Average number of gains per day: {:.2}", average_n_gains_per_day);
        println!("Average gain amount per day: {:.2}", average_n_gains_per_day * average_gain as f64);

    }
}




