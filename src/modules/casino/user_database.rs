use crate::casino::user::User;

use std::fs::File;
use std::io::{BufReader, BufWriter};
use std::path::{PathBuf, Path};

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::casino::user::UserAccountInfo;
use crate::time;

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
            .max_by_key(|u| u.balance())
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
        self.users.iter().map(|(_k, v)| v).collect()
    }

    /// Returns a pretty string of the top 10 players by balance
    pub fn display_top(&self) -> String {
        let mut users_vec = self.collect();

        users_vec.sort_by(|a, b| b.balance().cmp(&a.balance()));

        let top_data: Vec<(String, String)> = users_vec
            .iter()
            .take(10)
            .map(|u| {
                let bal = u.balance();
                (u.name().to_string(), crate::casino::user::format_money(bal))
            })
            .collect();

        format_top(&top_data)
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
            _ => &format!("{i}.")
        };

        let (name, value) = place;

        res.push_str(
            &format!("{first_symbol} {name} - {value}\n")
        );
    }
    res
}
