use crate::casino::user::User;

use std::fs::File;
use std::io::{BufReader, BufWriter};
use std::path::{PathBuf, Path};

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::casino::text;
use crate::casino::user::UserAccountInfo;
use crate::time;
use crate::time::display_time;

const TOP_PLAYERS_DISPLAYED: u64 = 10;

#[derive(Debug, Serialize, Deserialize)]
/// Contains all users
pub struct UserDatabase {
    #[serde(skip)]
    save_path: PathBuf,

    last_time_on_top_check: u64,
    users: HashMap<u64, User>,
}

#[derive(Debug)]
#[allow(dead_code)]
pub enum LoadError {
    IO(std::io::Error),
    Serde(serde_json::error::Error),
}

impl UserDatabase {

    /// Returns a new users database
    ///
    /// Doesn't write anything to disk
    fn new(save_path: &Path) -> Self {
        Self {
            save_path: save_path.to_path_buf(),
            users: HashMap::new(),
            last_time_on_top_check: time::unixtime(),
        }
    }

    /// Reads the database from a file and returns it
    pub fn load_or_create(save_path: &Path) -> Result<Self, LoadError> {
        if !save_path.exists() {

            let _file = File::create(save_path).map_err(|e| LoadError::IO(e))?;
            let new_self = Self::new(save_path);

            new_self.save()?;

            log::info!("New database created");

            return Ok(new_self);

        }
        let file = File::open(save_path).map_err(|e| LoadError::IO(e))?;
        let reader = BufReader::new(file);

        let mut database: Self = serde_json::from_reader(reader).map_err(|e| LoadError::Serde(e))?;

        database.save_path = save_path.to_path_buf();

        Ok(database)
    }

    /// Writes the database to a file
    pub fn save(&self) -> Result<(), LoadError> {
        let file = File::create(&self.save_path).map_err(LoadError::IO)?;
        let writer = BufWriter::new(file);

        serde_json::to_writer_pretty(writer, self).map_err(LoadError::Serde)?;

        Ok(())
    }

    pub fn add_user(&mut self, user: UserAccountInfo) {
        self.users.insert(user.id, User::new(user));
    } 

    pub fn get_user_mut(&mut self, id: u64) -> Option<&mut User> {
        self.users.get_mut(&id)
    }

    /// Returns mut reference to a player with highest balance
    fn get_top_player(&mut self) -> Option<&mut User> {
        self.users
            .iter_mut()
            .map(|(_k, v)| v)
            .max_by_key(|u| u.balance)
    }

    /// Updates the time_on_top_seconds field of the top player
    pub fn update_time_on_top(&mut self) {
        let now = time::unixtime();

        let time_elapsed = now - self.last_time_on_top_check;

        if let Some(top_player) = self.get_top_player() {
            top_player.time_on_top_seconds += time_elapsed;
        }
        self.last_time_on_top_check = now;
    }

    /// Distributes 'amount' from user with 'from_id' 
    /// across all active users
    ///
    /// Returns None if the user doesn't exist
    pub fn share(&mut self, from_id: u64, amount: i64) -> Option<String> {

        let recepients: Vec<u64> = self.users
            .iter()
            .filter(|(id, user)| user.is_active() && **id != from_id)
            .map(|(id, _)| *id)
            .collect();

        let recepients_count = recepients.len() as i64;

        if recepients_count < 1 {
            return Some(text::NO_ACTIVE_USERS.to_string());
        }

        if amount < recepients_count {
            return Some(format!("⚠️ Минимальная сумма для раздачи {}.", text::format_money(recepients_count)));
        }

        let sender = self.users.get_mut(&from_id)?;
        if let Err(e) = sender.check_balance(amount) {return Some(e);}

        let user_receive_amount = amount / recepients_count;
        let total_share_amount = user_receive_amount * recepients_count;

        sender.balance -= total_share_amount;

        for id in &recepients{
            let recepient = self.users.get_mut(id).expect("User is in database");
            recepient.balance += user_receive_amount;
        }

        let mut recepient_names = recepients.iter()
            .map(|id| self.users[id].name())
            .collect::<Vec<_>>();

        recepient_names.sort();

        let recepient_names_list = recepient_names.join(", ");

        Some(format!("🟩 Раздано каждому по {}:\n{recepient_names_list}", text::format_money(user_receive_amount)))
    }

    /// Returns the user who has the given handle
    ///
    /// Example handle: @user
    pub fn search_user_by_handle(&self, handle: &str) -> Option<&User> {

        for (_id, user) in &self.users {
            if let Some(h) = user.handle() && h == handle {
                return Some(user);
            }
        }
        None
    }

    /// Returns a vec of all users
    fn collect(&self) -> Vec<&User> {
        self.users.values().collect()
    }

    /// Returns a pretty string of the top TOP_PLAYERS_DISPLAYED players
    fn display_top_by<F, D>(&self, cmp: F, display: D) -> String
        where F: Fn(&User, &User) -> std::cmp::Ordering,
              D: Fn(&User) -> String {

        let mut users_vec = self.collect();

        users_vec.sort_by(|a, b| cmp(b, a)); // Sort users in descending order

        let top_data: Vec<(String, String)> = users_vec
            .iter()
            .take(TOP_PLAYERS_DISPLAYED as usize)
            .map(|user| (user.name().to_string(), display(user)))
            .collect();

        format_top(&top_data)
    }

    pub fn display_top(&self) -> String {
        "⭐️ Топ игроков\n\n".to_string() +
        &self.display_top_by(
            |u1, u2| u1.balance.cmp(&u2.balance),
            |u| text::format_money(u.balance))
    }

    pub fn display_top_max(&self) -> String {
        "🏆 Топ по рекордам\n\n".to_string() +
        &self.display_top_by(
            |u1, u2| u1.top_balance().cmp(&u2.top_balance()),
            |u| text::format_money(u.top_balance()))
    }

    pub fn display_top_time(&self) -> String {
        "👑 Топ по времени на первом месте\n\n".to_string() +
        &self.display_top_by(
            |u1, u2| u1.time_on_top_seconds.cmp(&u2.time_on_top_seconds),
            |u| display_time(u.time_on_top_seconds))
    }
}

/// Takes a slice of name-value pairs, returns formatted top list
fn format_top(data: &[(String, String)]) -> String {
    if data.is_empty() {return "Пусто...".to_string();}
    let mut res = String::new();

    for (i, place) in data.iter().enumerate() {
        let first_symbol = match i+1 {
            1 => "🥇",
            2 => "🥈",
            3 => "🥉",
            n => &format!("{n}.")
        };

        let (name, value) = place;

        res.push_str(
            &format!("{first_symbol} {name} - {value}\n")
        );
    }
    res
}
