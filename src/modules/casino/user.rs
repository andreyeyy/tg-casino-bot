use serde::{Deserialize, Serialize};
use rand::RngExt;
use rand::random;

use crate::time::{unixtime, display_time};
use crate::casino::bet_configuration::{BetConfiguration, BetAmount};

const MIN_BET_REWARD: i64 = 1;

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
    balance: i64,
    highest_balance: i64,
    pub time_on_top_seconds: u64,
    number_of_bets_placed: u64,

    next_gain_unixtime: u64,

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

            best_win: None,
            worst_loss: None,
        }
    }

    pub fn balance(&self) -> i64 {self.balance}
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

    fn gain_amount() -> i64 {
        let mut rng = rand::rng();

        let x: f64 = -10.0 * rng.random::<f64>().ln();
        let amount = 50 + (5.0 * x) as i64;
        return amount;
    }

    fn gain_timeout() -> u64 {
        let mut rng = rand::rng();

        let config = crate::config::get();
        let min_wait_time = config.gain_min_wait_time_hours;
        let max_wait_time = config.gain_max_wait_time_hours;

        3600 * rng.random_range(min_wait_time..max_wait_time)
    }

    /// Gives some money to the user, returns message
    pub fn gain(&mut self) -> String {
        let time = unixtime();
        
        if time < self.next_gain_unixtime {
            let next_gain = display_time(self.next_gain_unixtime - time);
            return format!("⏳ Следующее начисление доступно через {next_gain}");
        }

        let amount_gained = Self::gain_amount();

        self.balance += amount_gained;
        self.update_highest_balance();
        self.next_gain_unixtime = time + Self::gain_timeout();

        return format!("🟩 Начислено {}!", format_money(amount_gained));
    }

    /// Places a bet for the user
    pub fn bet(&mut self, bet: BetConfiguration) -> String {

        let amount: i64 = match bet.amount() {
            BetAmount::Amount(a) => *a,
            BetAmount::AllIn => self.balance,
        };

        if self.balance < amount || amount <= 0 {
            let bal = self.display_balance();
            return format!("⚠️ Не хватает денег. {bal}");
        }

        let p = 1.0 - bet.risk();
        let edge = 0.97;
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

/// 25330025 -> $25,330,025
pub fn format_money(amount: i64) -> String {
    let mut result = String::new();

    if amount < 0 {
        result.push('-');
    }
    let amount = amount.abs();

    result.push('$');

    let mut reverse_buffer = String::new();
    for (i, digit) in amount.to_string().chars().rev().enumerate() {
        reverse_buffer.push(digit);

        if i % 3 == 2 {
            reverse_buffer.push(',');
        }
    }
    if reverse_buffer.chars().last() == Some(',') {
        reverse_buffer.pop().unwrap();
    }

    result.push_str(&reverse_buffer.chars().rev().collect::<String>());

    result
}

/// Returns congratulations message for winning/losing 'amount'
fn bet_message(amount: i64) -> String {
    let formatted_amount_abs = format_money(amount.abs());
    if amount > 10_000_000 {
        format!("🌑🌘🌗🌕🌓🌒🌑\nС̷̺̰̺̩̠͕̭͈̮̈́̒̅̋̅͗̈͘В̷̰̑̆̔̿̎̽̈́͠Ё̷͔̦̤̣̟̬̪͔̯́̿͛́Р̵̫͛̏̇̾̏̑̄̽̀̎͠Х̶̬̭̱̤̳̱̞͚̼̟̉̑̽̌́̒̓̐̍̔ ̷̹̱́̓͐̎͆̒̅̚͝͝О̶̨͓̩̩͌̅̃̅̇͘М̶̀͒́͂͐̀̾̕͜ͅЕ̷̟̼͎̉̂͛̎Ѓ̵̢̢̞͓̜͖ͅА̷̟̼̪͉̻̀͠ ̶̢͖̭͙͑̊̌͑̆̔̎͠͝͝Б̸͉̹̤̲̲͉̃̃̇О̵̢̡̥͂́͑̐̀̿̆̓̕Ж̵̨̱̭͙̹͕̇̾̅̃Е̷̜͎͉̗͇̹̥͚̅́̈́͋̄͝С̸̬̰̋̋Т̶̰̥́͌͑̌̉̚В̴̼̳͖̲͓̺̓̅͂̓̀̎͘Е̵̯̗̝̩͙̏̅̑͌̈́̉͑̓͛̚Н̷̡̹̝͓̮͈͖̹̺̀̆̿̈́͋̾͒̊̕Н̶̠͊̂̓͊͊̆͝Ы̸̮̟͉̟͐Й̵̧̡͉̥̫̤͚͈͚̝̈́́͐͗̃̊̊̆̍́͌ ̷͎̩̭͎͎̯̄̏̀̒̿͗́̿͂͝В̷̛̞̩̰̲̼̥̺͎͓̉͌̈́̅̉͑̈́̔͠͝Ы̷̡̛͕̱͎̫̬͓̝͉͐͗́ͅИ̶̡̲̟̮̃̽̃Г̶̡͇͇̫̻̮͗͘Р̵̢̢̛͕̺̬̤͉̖̦̜̰͌̆̅̊̈́͠͠Ы̸̨̼̝̮̭̪̝̽̌͑͂͠͝Ш̴̧̛̬̩̣̏̌̍̎̉̏̚ {}!!!!!\n🌑🌘🌗🌕🌓🌒🌑", formatted_amount_abs)
    }
    else if amount > 1_000_000 {
        format!("🌌🌌🌌🌌🌌🌌🌌\nОМЕГА БЕСКОНЕЧНЫЙ ВЫИГРЫШ БОГА {}!!!!!\n🌌🌌🌌🌌🌌🌌🌌", formatted_amount_abs)
    }
    else if amount > 100_000 {
        format!("🟩💥🟩💥🟩💥🟩\nГАЛАКТИЧЕСКИЙ ВЫИГРЫШ {}!!!!!\n🟩💥🟩💥🟩💥🟩", formatted_amount_abs)
    }
    else if amount > 10_000 {
        format!("🟩🟩🟩 УЛЬТРА ВЫИГРЫШ {}!!! 🟩🟩🟩", formatted_amount_abs)
    }
    else if amount > 1_000{
        format!("🟩🟩 Ты выиграл {}!!! 🟩🟩", formatted_amount_abs)
    }
    else if amount >= 0{
        format!("🟩 Ты выиграл {}!", formatted_amount_abs)
    }
    else {
        format!("🟥 Ты проиграл {}...", formatted_amount_abs)
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_money1() {
        assert_eq!(format_money(0), "$0");
    }
    #[test]
    fn format_money2() {
        assert_eq!(format_money(1), "$1");
    }
    #[test]
    fn format_money3() {
        assert_eq!(format_money(1_000), "$1,000");
    }
    #[test]
    fn format_money4() {
        assert_eq!(format_money(10_000), "$10,000");
    }
    #[test]
    fn format_money5() {
        assert_eq!(format_money(100_000), "$100,000");
    }
    #[test]
    fn format_money6() {
        assert_eq!(format_money(1_234_567), "$1,234,567");
    }
    #[test]
    fn format_money7() {
        assert_eq!(format_money(-1_234_567), "-$1,234,567");
    }
}

