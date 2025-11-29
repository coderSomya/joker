use rand::Rng;
use std::collections::HashMap;
use crate::elements::{Card};
use rand::seq::SliceRandom;
use rand::thread_rng;


pub fn shuffle_cards(n:u32) -> Vec<HashMap<Card, u32>>{
    /*
    1..13 -> 4 each + joker
    
    */
    let mut deck = load_deck();

    let mut rng = rand::thread_rng();

    
    for _ in 1..=1000 {
        let i = rng.gen_range(0..deck.len());
        let j = rng.gen_range(0..deck.len());
        deck.swap(i, j);
    }
    
    for card in deck.clone(){
        if let Some(value) = card.value{ 
            println!("{}",value);
        } else {
            println!("JOKER");
        }
    }

    let mut hands: Vec<HashMap<Card, u32>> = Vec::new();
    let mut deck_ptr = 0;
    for i in 1..=n {
        let x = if i <= (53 % n) { 1 } else { 0 };
        let len = 53 / n + x;
        let start = deck_ptr as usize;
        let end = (deck_ptr + len - 1) as usize;
        let mut map: HashMap<Card, u32> = HashMap::new();
        for card in &deck[start..=end] {
            *map.entry(card.clone()).or_insert(0) += 1;
        }
        hands.push(map);
        deck_ptr += len;
    }

    hands
}

pub fn load_deck() -> Vec<Card>{
    let mut deck = Vec::new();

    for i in 1..=13{
        for j in 0..4{
            let card = Card{
                value: Some(i),
                is_joker: false
            };

            deck.push(card);
        }
    }

    let joker_card = Card{
        value: None,
        is_joker: true
    };

    deck.push(joker_card);

    return deck;
}

pub fn remove_pairs(mut cards: &mut HashMap<Card,u32>){
    let snapshot = cards.clone(); // iterate a snapshot
    
    for (key, value) in snapshot {
        cards.insert(key, value%2);
    };
}

pub fn random_key<K: Clone, V>(map: &HashMap<K, V>) -> Option<K> {
    let mut rng = thread_rng();
    let keys: Vec<_> = map.keys().cloned().collect();
    keys.choose(&mut rng).cloned()
}


#[test]
fn test_shuffle(){

    use super::*;
    let n = 3;
    let cards = shuffle_cards(n);

    // for player_cards in cards{
    //     let card = player_cards[0].clone();
    //     if let Some(value) = card.value{ 
    //         println!("{}",value);
    //         println!("{}",card.is_joker);
    //         println!("----------");
    //     } else {
    //         println!("{}", card.is_joker);
    //         println!("----------");
    //     }
    // }
}

#[test]
fn test_pair_removal(){
     use super::*;
     let card4 = Card{
        value: Some(4),
        is_joker: false
     };
     
     let card6 = Card{
        value: Some(6),
        is_joker: false
     };

     let card9 = Card{
        value: Some(9),
        is_joker: false
     };

     let mut hand: HashMap<Card, u32> = HashMap::new();

     hand.insert(card4, 15);
     hand.insert(card6, 16);

     remove_pairs(&mut hand);

     assert_eq!(hand.get(&card4), Some(1).as_ref());
     assert_eq!(hand.get(&card6), Some(0).as_ref());
}