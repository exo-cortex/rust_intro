// trait definitions
// `traits` are like capabilities. Often we want to make sure a type has a certain cabability.
trait CanOpenMouth {
    fn is_mouth_open(&self) -> bool;
}

// trait definition with it's own trait bound
// Any type that implements `CanSpeakTheirName` must also implement the trait `CanOpenMouth`.
trait CanSpeakTheirName: CanOpenMouth {
    fn say_the_name(&self) -> &str;
}

// structs with their trait implementations
struct Fish {
    mouth_open: bool,
}

impl CanOpenMouth for Fish {
    fn is_mouth_open(&self) -> bool {
        self.mouth_open
    }
}

struct LoudPerson {
    name: String,
}

impl CanOpenMouth for LoudPerson {
    fn is_mouth_open(&self) -> bool {
        true // mouth is always open.
    }
}

impl CanSpeakTheirName for LoudPerson {
    fn say_the_name(&self) -> &str {
        if self.is_mouth_open() {
            self.name.as_str()
        } else {
            "..."
        }
    }
}

fn main() {
    let our_loud_person = LoudPerson {
        name: "Donald".into(),
    };

    println!("Question: What is your name?");
    println!("Answer: My name is {}", our_loud_person.say_the_name());
}
