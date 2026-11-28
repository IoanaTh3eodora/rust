use rusqlite::Connection;
use std::fs;
trait T {
    fn get_name(&self) -> String;
    fn exec(&mut self, args: &[&str]);
}

struct PingCommand {}

impl T for PingCommand {
    fn get_name(&self) -> String {
        "ping".to_string()
    }
    fn exec(&mut self, _args: &[&str]) {
        println!("pong!");
    }
}

struct CountCommand {}

impl T for CountCommand {
    fn get_name(&self) -> String {
        "count".to_string()
    }
    fn exec(&mut self, args: &[&str]) {
        println!("counted {} args", args.len());
    }
}

struct TimesCommand {
    count: u32,
}
impl T for TimesCommand {
    fn get_name(&self) -> String {
        "times".to_string()
    }
    fn exec(&mut self, _args: &[&str]) {
        self.count += 1;
        println!("called {} times", self.count);
    }
}

struct UpperCommand {}
impl T for UpperCommand {
    fn get_name(&self) -> String {
        "upper".to_string()
    }
    fn exec(&mut self, args: &[&str]) {
        for word in args {
            print!("{} ", word.to_uppercase());
        }
        println!();
    }
}

struct BkCommand {
    conn: Connection,
}

impl BkCommand {
    fn new() -> rusqlite::Result<BkCommand> {
        let conn = Connection::open("bookmarks.db")?;
        let create = r"
        create table if not exists bookmarks (
            name text not null,
            url  text not null
        );
        ";
        conn.execute(create, ())?;
        Ok(BkCommand { conn })
    }

    fn add(&self, name: &str, url: &str) -> rusqlite::Result<()> {
        self.conn.execute(
            "insert into bookmarks (name, url) values (?1, ?2);",
            (name, url),
        )?;
        println!("added {}", name);
        Ok(())
    }

    fn search(&self, name: &str) -> rusqlite::Result<()> {
        let pattern = format!("%{}%", name);
        let mut stmt = self
            .conn
            .prepare("select name, url from bookmarks where name like ?1")?;
        let rows = stmt.query_map([pattern], |row| {
            let name: String = row.get("name")?;
            let url: String = row.get("url")?;
            Ok((name, url))
        })?;
        for row in rows {
            let (name, url) = row?;
            println!("{} -> {}", name, url);
        }
        Ok(())
    }
}

impl T for BkCommand {
    fn get_name(&self) -> String {
        "bk".to_string()
    }
    fn exec(&mut self, args: &[&str]) {
        let result = match args.first() {
            Some(&"add") => match (args.get(1), args.get(2)) {
                (Some(name), Some(url)) => self.add(name, url),
                _ => {
                    println!("usage: bk add <name> <url>");
                    return;
                }
            },
            Some(&"search") => match args.get(1) {
                Some(name) => self.search(name),
                None => {
                    println!("usage: bk search <name>");
                    return;
                }
            },
            _ => {
                println!("usage: bk add <name> <url> | bk search <name>");
                return;
            }
        };
        if let Err(e) = result {
            println!("database error: {}", e);
        }
    }
}

struct Terminal {
    commands: Vec<Box<dyn T>>,
}

impl Terminal {
    fn new() -> Terminal {
        Terminal {
            commands: Vec::new(),
        }
    }

    fn register(&mut self, command: Box<dyn T>) {
        self.commands.push(command);
    }

    fn run(&mut self) {
        let content = match fs::read_to_string("input.txt") {
            Ok(text) => text,
            Err(e) => {
                println!("error reading file: {}", e);
                return;
            }
        };

        for line in content.lines() {
            let mut words = line.split_whitespace();

            let name = match words.next() {
                Some(w) => w,
                None => continue,
            };

            let args: Vec<&str> = words.collect();

            if name == "stop" {
                break;
            }

            match self.commands.iter_mut().find(|c| c.get_name() == name) {
                Some(command) => command.exec(&args),
                None => {
                    let lower = name.to_lowercase();
                    if lower == "stop" || self.commands.iter().any(|c| c.get_name() == lower) {
                        println!("unknown command '{}', did you mean '{}'?", name, lower);
                    } else {
                        println!("unknown command '{}'", name);
                    }
                }
            }
        }
    }
}

fn main() {
    let mut terminal = Terminal::new();

    terminal.register(Box::new(PingCommand {}));
    terminal.register(Box::new(CountCommand {}));
    terminal.register(Box::new(TimesCommand { count: 0 }));
    terminal.register(Box::new(UpperCommand {}));

    match BkCommand::new() {
        Ok(bk) => terminal.register(Box::new(bk)),
        Err(e) => println!("could not open bookmarks database: {}", e),
    }

    terminal.run();
}
