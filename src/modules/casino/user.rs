use serde::{Deserialize, Serialize};
use rand::random;

use crate::time::{unixtime, display_time};
use crate::casino::bet_configuration::{BetConfiguration, BetAmount};
use crate::casino::GainTier;
use crate::casino::text::*;

const MIN_BET_REWARD: i64 = 1;
const INACTIVE_AFTER_SECONDS: u64 = 14 * (24 * 3600); // 14 days

#[derive(Debug, Serialize, Deserialize)]
pub struct UserAccountInfo {
    pub id: u64,
    pub handle: Option<String>,
    pub name: String,
}


#[derive(Debug, Serialize, Deserialize)]
pub struct BetRecord {
    pub unixtime: u64,
    pub amount: i64,
}


#[derive(Debug, Serialize, Deserialize)]
pub struct User {
    account: UserAccountInfo,
    pub balance: i64,
    highest_balance: i64,
    pub time_on_top_seconds: u64,
    number_of_bets_placed: u64,

    next_gain_unixtime: u64,

    #[serde(default)]
    next_gain_tier: GainTier,

    #[serde(default="unixtime")]
    last_active: u64,

    best_win: Option<BetRecord>,
    worst_loss: Option<BetRecord>,
}


impl User {
    pub fn new(account: UserAccountInfo) -> Self {
        Self {
            account: account,
            balance: 0,
            highest_balance: 0,
            time_on_top_seconds: 0,
            number_of_bets_placed: 0,

            next_gain_unixtime: 0,
            next_gain_tier: GainTier::default(),

            last_active: unixtime(),

            best_win: None,
            worst_loss: None,
        }
    }

    pub fn top_balance(&self) -> i64 {self.highest_balance}
    pub fn name(&self) -> &str {&self.account.name}
    pub fn handle(&self) -> Option<&str> {self.account.handle.as_deref()}

    pub fn update_info(&mut self, info: UserAccountInfo) {
        self.account.handle = info.handle;
        self.account.name = info.name;
        // user id doesnt change
    }

    fn update_highest_balance(&mut self) {
        if self.highest_balance < self.balance {
            self.highest_balance = self.balance;
        }
    }

    /// Gives some money to the user, returns message
    pub fn gain(&mut self) -> String {
        let time = unixtime();
        
        if time < self.next_gain_unixtime {
            let seconds_left = self.next_gain_unixtime - time;
            return self.next_gain_tier.wait_message(seconds_left);
        }

        let gain_reward = self.next_gain_tier.reward();

        self.balance += gain_reward.amount;
        self.update_highest_balance();

        let next_gain = GainTier::random();

        self.next_gain_unixtime = time + next_gain.timeout_seconds();

        self.next_gain_tier = next_gain;

        return gain_reward.message;
    }

    /// Returns Ok(()) if the user has at least 'amount'
    ///
    /// Returns Err(string) otherwise.
    pub fn check_balance(&self, amount: i64) -> Result<(), String> {
        if self.balance < amount || amount <= 0 {
            Err(format!("⚠️ Не хватает денег. {}", self.display_balance()))
        }
        else {
            Ok(())
        }
    }

    pub fn is_active(&self) -> bool {
        let now = unixtime();

        let time_inactive = now - self.last_active;

        time_inactive < INACTIVE_AFTER_SECONDS
    }

    pub fn update_activity(&mut self) {
        self.last_active = unixtime();
    }

    /// Places a bet for the user
    pub fn bet(&mut self, bet: BetConfiguration) -> String {

        let amount: i64 = match bet.amount() {
            BetAmount::Amount(a) => *a,
            BetAmount::AllIn => self.balance,
            BetAmount::Half=> self.balance / 2,
        };

        if let Err(e) = self.check_balance(amount) {return e;}

        let p = 1.0 - bet.risk();
        let edge = 0.99;
        let reward = (amount as f64 * edge * (1.0 - p) / p) as i64;

        if reward <= MIN_BET_REWARD {
            return format!("⚠️ Слишком слабая ставка");
        }

        let outcome: i64 =
        if random::<f64>() < p {
            reward
        } else {
            -amount
        };

        self.number_of_bets_placed += 1;
        self.balance += outcome;
        self.update_highest_balance();

        let now = unixtime();
        let record = BetRecord {
            unixtime: now,
            amount: outcome,
        };

        if outcome > 0 {
            if self.best_win.is_none() {
                self.best_win = Some(record);
            }
            else if let Some(previous_best) = &self.best_win {
                if outcome > previous_best.amount {
                    self.best_win = Some(record);
                }
            }
        }
        else {
            if self.worst_loss.is_none() {
                self.worst_loss = Some(record);
            }
            else if let Some(previous_worst) = &self.worst_loss {
                if outcome < previous_worst.amount {
                    self.worst_loss = Some(record);
                }
            }
        }

        return bet_message(outcome);
    }

    pub fn display_balance(&self) -> String {
        if self.balance == 0 {
            "У тебя $0.\nТыкай /gain чтоб получить денег.".to_string()
        }
        else {
            format!("У тебя {}.", format_money(self.balance))
        }
    }

    pub fn display_info(&self) -> String {

        let mut res = format!("💸 {} - {} 💸\n", self.name(), format_money(self.balance));

        if self.time_on_top_seconds > 0 {
            let time_on_top = display_time(self.time_on_top_seconds);
            res.push_str(&format!("👑 Время на топе: {time_on_top}\n"));
        }
        res.push_str(&format!("🏆 Максимальный баланс: {}\n\n", format_money(self.highest_balance)));

        res.push_str(&format!("Всего cтавок поставлено: {}\n", self.number_of_bets_placed));

        if let Some(best_win) = &self.best_win {
            let best_win = best_win.amount;
            res.push_str(&format!("🟩 Лучший выигрыш: {}\n", format_money(best_win)));
        }

        if let Some(worst_loss) = &self.worst_loss {
            let worst_loss = worst_loss.amount.abs();
            res.push_str(&format!("🟥 Худший проигрыш: {}\n", format_money(worst_loss)));
        }
        res
    }
}
