//! Reads the command line.
//!
//! Written by hand rather than with clap, because the commands, messages and exit
//! codes are the ones the Bash version already has.

use crate::addon::AddOn;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    Menu,
    Install(Vec<AddOn>),
    Remove(Vec<AddOn>),
    Update,
    Status,
    Help,
}

/// `args` doesn't include the program's own name. The error is the message to show.
pub fn parse(args: &[String]) -> Result<Action, String> {
    let (action, rest) = match args {
        [] => ("", args),
        [first, rest @ ..] => (first.as_str(), rest),
    };
    match action {
        "" | "menu" => Ok(Action::Menu),
        "install" => addons(action, rest).map(Action::Install),
        "remove" => addons(action, rest).map(Action::Remove),
        "update" => Ok(Action::Update),
        "status" => Ok(Action::Status),
        "help" | "-h" | "--help" => Ok(Action::Help),
        _ => Err(format!(
            "Unknown command '{action}'. See: plasma-extras help"
        )),
    }
}

fn addons(action: &str, ids: &[String]) -> Result<Vec<AddOn>, String> {
    if ids.is_empty() {
        return Err(format!(
            "Name the add-ons to {action}: {}",
            AddOn::all_ids()
        ));
    }
    let mut addons = Vec::new();
    for id in ids {
        let Some(addon) = AddOn::from_id(id) else {
            return Err(format!(
                "There's no add-on called '{id}'. Use: {}",
                AddOn::all_ids()
            ));
        };
        // Naming one twice shouldn't build it twice
        if !addons.contains(&addon) {
            addons.push(addon);
        }
    }
    Ok(addons)
}

pub fn usage() -> String {
    let mut addons = String::new();
    for addon in AddOn::ALL {
        addons += &format!("  {:<15}{}\n", addon.id(), addon.about());
    }
    format!(
        "\
Plasma Extras installs, updates and removes these add-ons:

{addons}
Start it without anything else for a menu, or name what to do:

  plasma-extras install lock-screen sound-format
  plasma-extras update                 updates or repairs the ones you have
  plasma-extras remove lock-screen
  plasma-extras status

It always uses the newest version. Your settings are kept when you update.
Guide and source: https://github.com/SugarButterBuns/plasma-extras
"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(args: &[&str]) -> Result<Action, String> {
        parse(&args.iter().map(ToString::to_string).collect::<Vec<_>>())
    }

    #[test]
    fn commands() {
        assert_eq!(run(&[]), Ok(Action::Menu));
        assert_eq!(run(&[""]), Ok(Action::Menu));
        assert_eq!(run(&["menu"]), Ok(Action::Menu));
        assert_eq!(run(&["status"]), Ok(Action::Status));
        assert_eq!(run(&["update", "ignored"]), Ok(Action::Update));
        for help in ["help", "-h", "--help"] {
            assert_eq!(run(&[help]), Ok(Action::Help));
        }
        assert_eq!(
            run(&["install", "sound-format", "lock-screen"]),
            Ok(Action::Install(vec![AddOn::SoundFormat, AddOn::LockScreen]))
        );
        assert_eq!(
            run(&["install", "lock-screen", "sound-format", "lock-screen"]),
            Ok(Action::Install(vec![AddOn::LockScreen, AddOn::SoundFormat]))
        );
        assert_eq!(
            run(&["remove", "login-screen"]),
            Ok(Action::Remove(vec![AddOn::LoginScreen]))
        );
    }

    #[test]
    fn mistakes() {
        assert_eq!(
            run(&["nonsense"]).unwrap_err(),
            "Unknown command 'nonsense'. See: plasma-extras help"
        );
        assert_eq!(
            run(&["install"]).unwrap_err(),
            "Name the add-ons to install: login-screen lock-screen sound-format"
        );
        assert_eq!(
            run(&["remove", "lock-screen", "banana"]).unwrap_err(),
            "There's no add-on called 'banana'. Use: login-screen lock-screen sound-format"
        );
    }
}
