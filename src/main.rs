use std::io::{self, Write};
use std::collections::HashMap;

#[derive(Debug, Clone)]
struct Message {
    user: String,
    content: String,
}

struct ChatRoom {
    messages: Vec<Message>,
    users: HashMap<String, bool>, // username -> is_active
}

impl ChatRoom {
    fn new() -> Self {
        ChatRoom {
            messages: Vec::new(),
            users: HashMap::new(),
        }
    }

    fn add_user(&mut self, username: String) {
        self.users.insert(username.clone(), true);
        println!("🎉 {} 님이 채팅방에 참여했습니다!", username);
    }

    fn send_message(&mut self, user: String, content: String) {
        let message = Message { user, content };
        self.messages.push(message.clone());
        println!("💬 {}: {}", message.user, message.content);
    }

    fn show_users(&self) {
        println!("\n👥 현재 참여자:");
        for (username, is_active) in &self.users {
            let status = if *is_active { "🟢" } else { "🔴" };
            println!("  {} {}", status, username);
        }
        println!();
    }

    fn show_recent_messages(&self, count: usize) {
        println!("\n📜 최근 메시지:");
        let start = if self.messages.len() > count {
            self.messages.len() - count
        } else {
            0
        };
        
        for message in &self.messages[start..] {
            println!("  💬 {}: {}", message.user, message.content);
        }
        println!();
    }
}

fn main() {
    println!("🚀 Simple Chat에 오신 것을 환영합니다!");
    println!("명령어: /help - 도움말, /users - 사용자 목록, /recent - 최근 메시지, /quit - 종료\n");

    let mut chat_room = ChatRoom::new();
    
    // 사용자 이름 입력
    print!("사용자 이름을 입력하세요: ");
    io::stdout().flush().unwrap();
    
    let mut username = String::new();
    io::stdin().read_line(&mut username).unwrap();
    let username = username.trim().to_string();
    
    chat_room.add_user(username.clone());
    
    // 메인 채팅 루프
    loop {
        print!("\n> ");
        io::stdout().flush().unwrap();
        
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let input = input.trim();
        
        match input {
            "/quit" => {
                println!("👋 채팅을 종료합니다. 안녕히 가세요!");
                break;
            }
            "/help" => {
                println!("\n📚 사용 가능한 명령어:");
                println!("  /help - 이 도움말 표시");
                println!("  /users - 현재 참여자 목록");
                println!("  /recent - 최근 메시지 5개 표시");
                println!("  /quit - 채팅 종료");
                println!("  그 외에는 메시지로 전송됩니다.\n");
            }
            "/users" => {
                chat_room.show_users();
            }
            "/recent" => {
                chat_room.show_recent_messages(5);
            }
            _ => {
                if !input.is_empty() {
                    chat_room.send_message(username.clone(), input.to_string());
                }
            }
        }
    }
}