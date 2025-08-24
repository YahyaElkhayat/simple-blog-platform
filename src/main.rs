use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::io::{self, Write};
use std::path::Path;

#[derive(Serialize, Deserialize, Debug, Clone)]
struct BlogPost {
    id: u32,
    title: String,
    content: String,
    author: String,
    created_at: DateTime<Utc>,
    tags: Vec<String>,
}

struct BlogPlatform {
    posts: HashMap<u32, BlogPost>,
    next_id: u32,
    data_file: String,
}

impl BlogPlatform {
    fn new() -> Self {
        let data_file = "blog_posts.json".to_string();
        let mut platform = BlogPlatform {
            posts: HashMap::new(),
            next_id: 1,
            data_file,
        };
        platform.load_posts();
        platform
    }

    fn load_posts(&mut self) {
        if Path::new(&self.data_file).exists() {
            match fs::read_to_string(&self.data_file) {
                Ok(content) => {
                    if let Ok(posts) = serde_json::from_str::<HashMap<u32, BlogPost>>(&content) {
                        self.posts = posts;
                        // Set next_id to be one more than the highest existing id
                        self.next_id = self.posts.keys().max().unwrap_or(&0) + 1;
                    }
                }
                Err(e) => println!("Warning: Could not read blog posts file: {}", e),
            }
        }
    }

    fn save_posts(&self) {
        match serde_json::to_string_pretty(&self.posts) {
            Ok(json) => {
                if let Err(e) = fs::write(&self.data_file, json) {
                    println!("Error saving posts: {}", e);
                } else {
                    println!("Posts saved successfully!");
                }
            }
            Err(e) => println!("Error serializing posts: {}", e),
        }
    }

    fn create_post(&mut self) {
        println!("\n=== Create New Blog Post ===");
        
        print!("Enter post title: ");
        io::stdout().flush().unwrap();
        let mut title = String::new();
        io::stdin().read_line(&mut title).expect("Failed to read title");
        let title = title.trim().to_string();

        if title.is_empty() {
            println!("Title cannot be empty!");
            return;
        }

        print!("Enter author name: ");
        io::stdout().flush().unwrap();
        let mut author = String::new();
        io::stdin().read_line(&mut author).expect("Failed to read author");
        let author = author.trim().to_string();

        println!("Enter post content (type 'END' on a new line to finish):");
        let mut content = String::new();
        loop {
            let mut line = String::new();
            io::stdin().read_line(&mut line).expect("Failed to read content");
            if line.trim() == "END" {
                break;
            }
            content.push_str(&line);
        }

        print!("Enter tags (comma-separated, optional): ");
        io::stdout().flush().unwrap();
        let mut tags_input = String::new();
        io::stdin().read_line(&mut tags_input).expect("Failed to read tags");
        let tags: Vec<String> = tags_input
            .trim()
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();

        let post = BlogPost {
            id: self.next_id,
            title,
            content: content.trim().to_string(),
            author,
            created_at: Utc::now(),
            tags,
        };

        self.posts.insert(self.next_id, post.clone());
        self.next_id += 1;
        self.save_posts();

        println!("\n✅ Blog post created successfully with ID: {}", post.id);
    }

    fn list_posts(&self) {
        println!("\n=== All Blog Posts ===");
        
        if self.posts.is_empty() {
            println!("No blog posts found. Create your first post!");
            return;
        }

        let mut posts: Vec<&BlogPost> = self.posts.values().collect();
        posts.sort_by(|a, b| b.created_at.cmp(&a.created_at)); // Sort by newest first

        for post in posts {
            println!("\n📝 ID: {} | Title: {}", post.id, post.title);
            println!("👤 Author: {} | 📅 Created: {}", post.author, post.created_at.format("%Y-%m-%d %H:%M UTC"));
            
            if !post.tags.is_empty() {
                println!("🏷️  Tags: {}", post.tags.join(", "));
            }
            
            // Show first 100 characters of content
            let preview = if post.content.len() > 100 {
                format!("{}...", &post.content[..100])
            } else {
                post.content.clone()
            };
            println!("📄 Preview: {}\n", preview);
            println!("{}", "-".repeat(50));
        }
    }

    fn read_post(&self) {
        print!("\nEnter post ID to read: ");
        io::stdout().flush().unwrap();
        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Failed to read input");
        
        match input.trim().parse::<u32>() {
            Ok(id) => {
                if let Some(post) = self.posts.get(&id) {
                    println!("\n=== {} ===", post.title);
                    println!("👤 Author: {}", post.author);
                    println!("📅 Created: {}", post.created_at.format("%Y-%m-%d %H:%M UTC"));
                    
                    if !post.tags.is_empty() {
                        println!("🏷️  Tags: {}", post.tags.join(", "));
                    }
                    
                    println!("\n📄 Content:");
                    println!("{}", "-".repeat(50));
                    println!("{}", post.content);
                    println!("{}", "-".repeat(50));
                } else {
                    println!("❌ Post with ID {} not found!", id);
                }
            }
            Err(_) => println!("❌ Please enter a valid number!"),
        }
    }

    fn search_posts(&self) {
        print!("\nEnter search term: ");
        io::stdout().flush().unwrap();
        let mut query = String::new();
        io::stdin().read_line(&mut query).expect("Failed to read search query");
        let query = query.trim().to_lowercase();

        if query.is_empty() {
            println!("Search query cannot be empty!");
            return;
        }

        let mut found_posts: Vec<&BlogPost> = self.posts.values()
            .filter(|post| {
                post.title.to_lowercase().contains(&query) ||
                post.content.to_lowercase().contains(&query) ||
                post.author.to_lowercase().contains(&query) ||
                post.tags.iter().any(|tag| tag.to_lowercase().contains(&query))
            })
            .collect();

        if found_posts.is_empty() {
            println!("❌ No posts found matching '{}'", query);
            return;
        }

        found_posts.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        
        println!("\n🔍 Search Results for '{}' ({} found):", query, found_posts.len());
        
        for post in found_posts {
            println!("\n📝 ID: {} | Title: {}", post.id, post.title);
            println!("👤 Author: {} | 📅 Created: {}", post.author, post.created_at.format("%Y-%m-%d %H:%M UTC"));
            
            if !post.tags.is_empty() {
                println!("🏷️  Tags: {}", post.tags.join(", "));
            }
            println!("{}", "-".repeat(30));
        }
    }

    fn show_stats(&self) {
        println!("\n=== Blog Statistics ===");
        println!("📊 Total posts: {}", self.posts.len());
        
        if !self.posts.is_empty() {
            // Count posts by author
            let mut author_counts: HashMap<&String, usize> = HashMap::new();
            for post in self.posts.values() {
                *author_counts.entry(&post.author).or_insert(0) += 1;
            }
            
            println!("\n👥 Posts by author:");
            for (author, count) in author_counts {
                println!("   {} {}: {}", if count > 1 { "👤" } else { "👤" }, author, count);
            }
            
            // Most recent post
            let most_recent = self.posts.values()
                .max_by_key(|post| post.created_at)
                .unwrap();
            println!("\n🕒 Most recent post: '{}' by {} ({})", 
                    most_recent.title, 
                    most_recent.author, 
                    most_recent.created_at.format("%Y-%m-%d %H:%M UTC"));
        }
    }

    fn run(&mut self) {
        println!("🌟 Welcome to Simple Blog Platform! 🌟");
        
        loop {
            println!("\n=== Main Menu ===");
            println!("1. 📝 Create new post");
            println!("2. 📋 List all posts");
            println!("3. 📖 Read a post");
            println!("4. 🔍 Search posts");
            println!("5. 📊 Show statistics");
            println!("6. 🚪 Exit");
            print!("\nChoose an option (1-6): ");
            io::stdout().flush().unwrap();

            let mut input = String::new();
            io::stdin().read_line(&mut input).expect("Failed to read input");
            
            match input.trim() {
                "1" => self.create_post(),
                "2" => self.list_posts(),
                "3" => self.read_post(),
                "4" => self.search_posts(),
                "5" => self.show_stats(),
                "6" => {
                    println!("\n👋 Thank you for using Simple Blog Platform! Goodbye!");
                    break;
                }
                _ => println!("❌ Invalid option! Please choose 1-6."),
            }
        }
    }
}

fn main() {
    let mut blog = BlogPlatform::new();
    blog.run();
}
