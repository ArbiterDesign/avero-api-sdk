// Generated from the API reference. Do not edit.
use avero_api::{Avero, SignedInPlayer};
use serde::Serialize;
use serde_json::{Value, to_value};

use crate::server::{Example, floats};

fn json<T: Serialize>(result: Result<T, avero_api::Error>) -> Value {
    floats(&to_value(result.unwrap()).unwrap())
}

pub async fn call(avero: &Avero, example: &Example) -> Value {
    let args: Vec<_> = example.args.iter().map(|a| a.as_str().unwrap()).collect();
    match (example.resource.as_str(), example.method.as_str()) {
        ("players", "find") => {
            let request = avero.players().find(args[0]);
            json(request.await)
        }
        ("players", "get") => {
            let request = avero.players().get(args[0]);
            json(request.await)
        }
        ("players", "stats") => {
            let request = avero.players().stats(args[0]);
            json(request.await)
        }
        ("players", "weapons") => {
            let request = avero.players().weapons(args[0]);
            json(request.await)
        }
        ("players", "career") => {
            let request = avero.players().career(args[0]);
            json(request.await)
        }
        ("players", "form") => {
            let request = avero.players().form(args[0]);
            json(request.await)
        }
        ("players", "leaderboard") => {
            let request = avero.players().leaderboard(
                to_value(args[0]).and_then(serde_json::from_value).unwrap(),
                Default::default(),
            );
            json(request.await)
        }
        ("players", "matches") => {
            let request = avero.players().matches(args[0], Default::default());
            json(request.page(1).await.map(|page| page.items))
        }
        ("matches", "get") => {
            let request = avero.matches().get(args[0]);
            json(request.await)
        }
        ("matches", "player") => {
            let request = avero.matches().player(args[0], args[1]);
            json(request.await)
        }
        ("matches", "kills") => {
            let request = avero.matches().kills(args[0], Default::default());
            json(request.await)
        }
        ("matches", "duels") => {
            let request = avero.matches().duels(args[0]);
            json(request.await)
        }
        ("stats", "weapons") => {
            let request = avero.stats().weapons(Default::default());
            json(request.await)
        }
        ("stats", "weapon") => {
            let request = avero.stats().weapon(args[0], Default::default());
            json(request.await)
        }
        ("stats", "maps") => {
            let request = avero.stats().maps(Default::default());
            json(request.await)
        }
        ("stats", "modes") => {
            let request = avero.stats().modes(Default::default());
            json(request.await)
        }
        ("stats", "queue") => {
            let request = avero.stats().queue(Default::default());
            json(request.await)
        }
        ("game", "weapons") => {
            let request = avero.game().weapons();
            json(request.await)
        }
        ("game", "weapon") => {
            let request = avero.game().weapon(args[0]);
            json(request.await)
        }
        ("game", "damage") => {
            let request = avero.game().damage(args[0], Default::default());
            json(request.await)
        }
        ("game", "cosmetics") => {
            let request = avero.game().cosmetics();
            json(request.await)
        }
        ("game", "maps") => {
            let request = avero.game().maps();
            json(request.await)
        }
        ("game", "modes") => {
            let request = avero.game().modes();
            json(request.await)
        }
        ("game", "shop") => {
            let request = avero.game().shop();
            json(request.await)
        }
        ("game", "season") => {
            let request = avero.game().season();
            json(request.await)
        }
        ("game", "patchNotes") => {
            let request = avero.game().patch_notes();
            json(request.page(1).await.map(|page| page.items))
        }
        (resource, method) => panic!("no test for {resource}.{method}"),
    }
}

pub async fn call_signed_in(player: &SignedInPlayer, method: &str) -> Value {
    match method {
        "profile" => json(player.profile().await),
        "stats" => json(player.stats().await),
        "weapons" => json(player.weapons().await),
        "career" => json(player.career().await),
        "form" => json(player.form().await),
        "inventory" => json(player.inventory().await),
        "loadouts" => json(player.loadouts().await),
        method => panic!("no test for {method}"),
    }
}
