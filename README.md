# Simple Blog Platform 🌟

A simple command-line blog platform built in Rust that allows you to create, read, search, and manage blog posts stored as JSON files.

## Features ✨

- **Create Blog Posts**: Write new blog posts with title, author, content, and tags
- **List Posts**: View all your blog posts with previews
- **Read Posts**: Read full blog posts by ID
- **Search**: Search through posts by title, content, author, or tags
- **Statistics**: View blog statistics including post counts and recent activity
- **Persistent Storage**: All posts are saved to a JSON file (`blog_posts.json`)

## Installation & Usage 🚀

### Prerequisites
- Rust (1.70+ recommended)
- Cargo (comes with Rust)

### Running the Application

1. **Clone or navigate to the project directory**:
   ```bash
   cd simple_blog_platform
   ```

2. **Build and run the application**:
   ```bash
   cargo run
   ```

   Or build first, then run:
   ```bash
   cargo build
   ./target/debug/simple_blog_platform
   ```

## How to Use 📖

When you run the application, you'll see a main menu with 6 options:

```
=== Main Menu ===
1. 📝 Create new post
2. 📋 List all posts
3. 📖 Read a post
4. 🔍 Search posts
5. 📊 Show statistics
6. 🚪 Exit
```

### Creating a Blog Post

1. Select option `1`
2. Enter the post title
3. Enter the author name
4. Write your content (type `END` on a new line when finished)
5. Optionally add tags (comma-separated)

### Reading Posts

- Use option `2` to list all posts with previews
- Use option `3` to read a specific post by entering its ID

### Searching

- Use option `4` to search through all posts
- Search works across titles, content, authors, and tags

### Statistics

- Use option `5` to see blog statistics including:
  - Total number of posts
  - Posts by author
  - Most recent post information

## Data Storage 💾

All blog posts are automatically saved to `blog_posts.json` in the same directory as the executable. The data persists between sessions, so your posts won't be lost when you restart the application.

## Project Structure 📁

```
simple_blog_platform/
├── src/
│   └── main.rs          # Main application code
├── Cargo.toml           # Project configuration and dependencies
├── README.md            # This file
└── blog_posts.json      # Generated when you create your first post
```

## Dependencies 📦

- **serde**: For serialization/deserialization
- **serde_json**: For JSON handling
- **chrono**: For date/time handling

## Example Usage 💡

1. **Start the application**: `cargo run`
2. **Create your first post**: Choose option 1
3. **List your posts**: Choose option 2 to see all posts
4. **Read a specific post**: Choose option 3 and enter the post ID
5. **Search for content**: Choose option 4 and enter search terms

## Features in Detail 🔍

### Blog Post Structure
Each blog post contains:
- **ID**: Unique identifier (auto-generated)
- **Title**: Post title
- **Content**: Main post content
- **Author**: Author name
- **Created At**: Timestamp (UTC)
- **Tags**: Optional tags for categorization

### Search Functionality
The search feature looks through:
- Post titles
- Post content
- Author names
- Tags

### Data Persistence
- Posts are saved automatically after creation
- Data is stored in JSON format for easy backup and portability
- The application loads existing posts on startup

## Contributing 🤝

This is a simple educational project. Feel free to fork it and add your own features!

## License 📄

This project is open source and available under the [MIT License](https://opensource.org/licenses/MIT).
