/*
is_joker tells whether the card is a joker card or not, in that case, the value will be None.
otherwise the value will be Some(value) , where value ranges from [1,13]
*/

use std::collections::HashMap;
use crate::utils::{random_key};

#[derive(Clone, Eq, PartialEq, Hash, Copy)]
pub struct Card{
    pub value: Option<u8>,
    pub is_joker: bool
}

#[derive(Clone)]
pub enum PlayerStatus{
    PLAYING,
    WON
}

#[derive(Clone)]
pub struct Player{
    pub name: String,
    pub cards: HashMap<Card, u32>,
    pub status: PlayerStatus
}

impl Player{
    pub fn new(name: String, cards: HashMap<Card, u32>) -> Self{
        Player{
            name,
            cards,
            status: PlayerStatus::PLAYING
        }
    }

    pub fn extract_random_card(&mut self) -> Card{
        let random_key = random_key(self.cards);

        self.cards.remove(random_key);

        random_key
    }

    pub fn insert_card(&mut self, card: Card){
        if self.contains(card){
            let _ = self.extract_random_card();
        } else {
            self.cards.insert(card, 1);
        }
    }
}

impl PartialEq for Player {
    fn eq(&self, other: &Player) -> bool {
        self.name == other.name
    }
}