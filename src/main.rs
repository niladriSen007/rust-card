use rand::{rng, seq::SliceRandom};

// Here Spring boot annotations are called as attributes which adds extra features
#[derive(Debug)]
struct Deck {
    cards: Vec<String>,
}

impl Deck {
    // Associated Function
    fn new() -> Self {
        let suits = ["Hearts", "Foot"];
        let names = ["Niladri", "Rust", "Go"];
        let mut cards = vec![];

        for suit in suits {
            for name in names {
                cards.push(format!("{} of {}", suit, name))
            }
        }

        // return Deck { cards };
        Deck { cards } // Implicit Return
    }

    // Methods
    fn shuffle(&mut self) {
        println!("Started Shuffling...");
        let mut rng = rng();
        self.cards.shuffle(&mut rng);
        println!("---------------------");
        println!("Shuffling Ended😊");
    }

    fn deal(&mut self, num_of_cards: usize) -> Vec<String> {
        self.cards.split_off(self.cards.len() - num_of_cards)
    }
}

fn main() {
    let mut deck = Deck::new();
    println!("Before shuffling \n {:#?}", deck.cards);
    deck.shuffle();
    println!("After shuffling \n {:#?}", deck.cards);
    let new_deck = deck.deal(2);
    println!("New splitted Deck \n {:#?}", new_deck)
}
