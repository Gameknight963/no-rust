fn main() {
    let mut pair = Pair::<i32, String>::new(4, String::from("templates"));
    println!("{} {}", pair.first, pair.second);
    pair.set_first(7);
    println!("{}", pair.get_first());

    let present = Maybe::<i32>::some(42);
    println!("{}", present.is_some());
    println!("{}", unwrap(present, 99));
    let absent = Maybe::<i32>::None;
    println!("{}", absent.is_some());
    println!("{}", unwrap(absent, 99));
    println!("{}", Maybe::<String>::Some(String::from("hello")).unwrap_or(String::from("bad")));

    let packet = Packet::<i32>::Named { value: 17 };
    println!("{}", packet_value(packet));
    println!("{}", packet_value(Packet::<i32>::One(18)));
    println!("{}", packet_value(Packet::<i32>::Both(19, 20)));
    println!("{}", packet_value(Packet::<i32>::Empty));
    let nested = Maybe::<Maybe<i32>>::Some(Maybe::<i32>::Some(23));
    println!("{}", nested.unwrap_or(Maybe::<i32>::None).unwrap_or(0));

    match Maybe::<i32>::Some(31) {
        Maybe::<i32>::Some(value) => { println!("{}", value); }
        Maybe::<i32>::None => {}
    }
    println!("{}", borrowed(&Maybe::<String>::Some(String::from("borrowed"))));
}

struct Pair<A, B> { first: A, second: B }

// Impl parameter names deliberately differ from the declaration.
impl<X, Y> Pair<X, Y> {
    fn new(first: X, second: Y) -> Self { Self { second, first } }
    fn set_first(&mut self, replacement: X) {
        self.first = replacement;
    }
    fn get_first(&self) -> &X { &self.first }
}

enum Maybe<T> { None, Some(T) }
impl<U> Maybe<U> {
    fn some(value: U) -> Self { Self::Some(value) }
    fn is_some(&self) -> bool {
        match self { Self::Some(_) => true, Self::None => false }
    }
    fn unwrap_or(self, fallback: U) -> U {
        match self { Self::Some(value) => value, Self::None => fallback }
    }
}

enum Packet<T> { Empty, One(T), Named { value: T }, Both(T, T) }
fn packet_value(packet: Packet<i32>) -> i32 {
    match packet {
        Packet::Empty => 0,
        Packet::One(value) => value,
        Packet::Named { value } => value,
        Packet::Both(first, second) => first + second,
    }
}

fn unwrap<T>(value: Maybe<T>, fallback: T) -> T { value.unwrap_or(fallback) }
fn borrowed<T>(value: &Maybe<T>) -> bool {
    match value { Maybe::Some(_) => true, Maybe::None => false }
}
