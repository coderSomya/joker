
use crate::elements::{Player, PlayerStatus};
use crate::utils::{shuffle_cards, remove_pairs};
use crate::linked_list::{LinkedList};

pub struct Game {
    players: LinkedList<Player>,
}

impl Game {
    pub fn new(player_names: Vec<String>) -> Self{
        let n = player_names.len();
        let mut players: Vec<Player> = Vec::new();
        let player_cards = shuffle_cards(n as u32);
        for i in 0..n {
            let player = Player {
                name: player_names[i].clone(),
                cards: player_cards[i].clone(),
                status: PlayerStatus::PLAYING,
            };
            players.push(player);
        }
        Game {
            players: LinkedList::from_vec(players)
        }
    }

    pub fn start(&self){
        
    }

    // pub fn is_over(&self){
    //     return !self.players.head.unwrap().next.unwrap() None
    // }

}
