//! Settings, to-dos and events in one file, for the time after Windows is installed anew.
use crate::config::Config;
use crate::store::{OwnEvent, Todo};

#[derive(Clone, Debug, PartialEq)]
pub struct Backup {
    pub config: Config,
    pub todos: Vec<Todo>,
    pub events: Vec<OwnEvent>,
}
impl Backup {
    pub fn write(&self) -> Result<String, toml::ser::Error> {
        let mut t = toml::Table::try_from(&self.config)?;
        t.insert("todos".into(), toml::Value::try_from(&self.todos)?);
        t.insert("events".into(), toml::Value::try_from(&self.events)?);
        toml::to_string_pretty(&t)
    }
    /// `None` if it is some other file, or a damaged one. The lists may be missing.
    pub fn read(text: &str) -> Option<Backup> {
        let mut t = text.parse::<toml::Table>().ok()?;
        if !["general", "look", "bar"].iter().all(|k| t.get(*k).is_some_and(|v| v.is_table())) {
            return None;
        }
        let mut list = |k| t.remove(k).unwrap_or(toml::Value::Array(vec![]));
        Some(Backup { todos: list("todos").try_into().ok()?, events: list("events").try_into().ok()?, config: Config::parse(text) })
    }
    /// Put its lists with those that are there. Nothing is taken away or entered twice.
    pub fn add_lists(self, todos: &mut Vec<Todo>, events: &mut Vec<OwnEvent>) {
        for t in self.todos {
            if !todos.iter().any(|x| x.text == t.text && x.day == t.day) {
                todos.push(t);
            }
        }
        for e in self.events {
            if !events.contains(&e) {
                events.push(e);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::date::Date;

    fn todo(text: &str, done: bool) -> Todo {
        Todo { text: text.into(), done, day: Date::new(2026, 12, 28) }
    }
    fn some() -> Backup {
        let mut config = Config::default();
        config.look.background = "#123456".into();
        config.general.name = "Ada".into();
        Backup { config, todos: vec![todo("Milk", false), todo("Bread \"rye\"", true)], events: vec![OwnEvent { title: "Bank".into(), start: 1_800_000_000 }] }
    }
    #[test]
    fn comes_back_as_it_was() {
        assert_eq!(Backup::read(&some().write().unwrap()), Some(some()));
        let empty = Backup { config: Config::default(), todos: vec![], events: vec![] };
        assert_eq!(Backup::read(&empty.write().unwrap()), Some(empty.clone()));
        // Saved before the lists were in it.
        assert_eq!(Backup::read(&toml::to_string_pretty(&Config::default()).unwrap()), Some(empty));
    }
    #[test]
    fn reads_only_what_is_ours() {
        let bad = some().write().unwrap().replace("Milk", "Milk\"");
        let odd = format!("todos = 3\n{}", toml::to_string_pretty(&Config::default()).unwrap());
        for foreign in ["", "\u{89}PNG", "[package]\nname = \"x\"", "look = 3", "[look", &bad, &odd] {
            assert_eq!(Backup::read(foreign), None, "{foreign}");
        }
    }
    #[test]
    fn keeps_what_is_there() {
        let (mut todos, mut events) = (vec![todo("Milk", true), todo("New", false)], vec![]);
        for _ in 0..2 {
            some().add_lists(&mut todos, &mut events);
        }
        assert_eq!(todos, [todo("Milk", true), todo("New", false), todo("Bread \"rye\"", true)]);
        assert_eq!(events, some().events);
    }
}
