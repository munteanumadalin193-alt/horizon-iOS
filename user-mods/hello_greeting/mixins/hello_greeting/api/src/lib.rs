use horizon_client::mod_api::{Hooks, Host, PlayerLoggedInEvent, Text};

pub fn hooks() -> Box<dyn Hooks> {
    Box::new(HelloGreeting)
}

struct HelloGreeting;

impl Hooks for HelloGreeting {
    fn player_logged_in(&self, host: &mut dyn Host, event: &mut PlayerLoggedInEvent<'_>) {
        host.tell(event.player, Text::literal(format!("Hello, {}!", event.name)));
    }
}
