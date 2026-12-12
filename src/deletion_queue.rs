use std::collections::VecDeque;
use std::sync::Arc;
use tokio::sync::RwLock;

use teloxide::prelude::*;
use teloxide::RequestError;
use teloxide::types::*;

use crate::{HandlerError, time, config};

pub type DeletionQueue = Arc<RwLock<VecDeque<MessageDeletion>>>;

#[derive(Debug)]
pub struct MessageDeletion {
    chat_id: ChatId,
    message_id: MessageId,
    deletion_unixtime: u64,
}

pub async fn deletion_worker(bot: Bot, queue: DeletionQueue) {
    loop {
        let now = crate::time::unixtime();

        let next_check: i64 = {
            let queue = queue.read().await;
            match queue.get(0) {
                None => 1,
                Some(job) => {
                    job.deletion_unixtime as i64 - now as i64
                }
            }
        };

        if next_check <= 0 {
            let mut queue = queue.write().await;

            if let Some(job) = queue.pop_front() {
                if let Err(_e) = bot.delete_message(job.chat_id, job.message_id).await {
                    log::warn!("Error deleting message: id={}", job.message_id);
                }
                else {
                    log::info!("Deleted message id={}", job.message_id);
                }
                continue;
            }
        }

        tokio::time::sleep(std::time::Duration::from_secs(next_check as u64)).await;

    }
}

/// If the message is a reply to one on the queue, remove it from the queue
pub async fn message_handler(queue: DeletionQueue, msg: Message) -> Result<(), HandlerError> {

    if let Some(original_message) = msg.reply_to_message() {
        remove_from_queue(queue, original_message.id).await;
    }

    Ok(())
}

pub async fn reaction_handler(queue: DeletionQueue, reaction: MessageReactionUpdated) -> Result<(), HandlerError> {
    remove_from_queue(queue, reaction.message_id).await;
    Ok(())
}

async fn remove_from_queue(queue: DeletionQueue, id: MessageId) {
    let mut queue = queue.write().await;

    if let Some(i) = queue.iter().position(|m| m.message_id == id) {
        queue.remove(i);
        log::info!("Cancelled deletion of id={}", id);
    }
}

pub async fn push_to_queue(queue: DeletionQueue, chat_id: ChatId, message_id: MessageId) {

    let message_deletion = MessageDeletion {
        chat_id,
        message_id,
        deletion_unixtime: time::unixtime() + config::get().deletion_time_seconds,
    };

    let mut queue = queue.write().await;

    queue.push_back(message_deletion);

    let max_queue_size = config::get().max_deletion_queue_size;

    log::info!("[queue size {}/{}] Pushed message for deletion id={}", queue.len(), max_queue_size, message_id);

    if queue.len() > max_queue_size {
        let unprocessed_deletion = queue.pop_front().unwrap();
        log::warn!("Queue reached max size. Ignoring id={}", unprocessed_deletion.message_id);
    }
}

pub async fn send_message(queue: DeletionQueue, bot: Bot, chat_id: ChatId, text: &str) -> Result<Message, RequestError> {
    let msg = bot.send_message(chat_id, text).await?;

    log::info!("Sent message (id={}): \"{}...\"", msg.id, text.chars().collect::<String>().replace('\n', " "));

    push_to_queue(queue, chat_id, msg.id).await;

    Ok(msg)
}
