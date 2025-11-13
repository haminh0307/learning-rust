fn main() {
    let ordinals = [
        "first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth",
        "tenth", "eleventh", "twelfth",
    ];
    let gifts = [
        "a partridge in a pear tree",
        "two turtle doves",
        "three French hens",
        "four calling birds",
        "five golden rings",
        "six geese a-laying",
        "seven swans a-swimming",
        "eight maids a-milking",
        "nine ladies dancing",
        "ten lords a-leaping",
        "eleven pipers piping",
        "twelve drummers drumming",
    ];

    for day in 0..12 {
        println!("on the {} day of Christmas", ordinals[day]);
        println!("my true love gave to me");
        for gift in gifts.get(1..=day).unwrap().iter().rev() {
            println!("{}", gift);
        }
        if day > 0 {
            print!("and ")
        }

        print!("{}", gifts[0]);

        match day {
            2 => print!(" (how wonderful)"),
            4 => print!(" (fantastic)"),
            7 => print!(" (beautiful)"),
            10 => print!(" (how lovely)"),
            _ => {}
        }

        println!("\n");
    }
}
