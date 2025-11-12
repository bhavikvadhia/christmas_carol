fn main() {
    let gifts = [
        "a Partridge in a Pear Tree.",
        "two Turtle Doves,",
        "three French Hens,",
        "four Calling Birds,",
        "five Gold Rings,",
        "six Geese a Laying,",
        "seven Swans a Swimming,",
        "eight Maids a Milking,",
        "nine Ladies Dancing,",
        "ten Lords a Leaping,",
        "eleven Pipers Piping,",
        "twelve Drummers Drumming,",
    ];

    let first_line_suffix = "day of Christmas, my true love gave to me,";
    let days: [&str; 12] = [
        "first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth",
        "tenth", "eleventh", "twelfth",
    ];
    let mut index = 0;
    for element in days.iter() {
        let first_line = format!("On the {} {}", element, first_line_suffix);
        println!("{first_line}");
        for j in (0..=index).rev() {
            if j == 0 && index != 0 {
                println!("and {}", gifts[j]);
            } else {
                println!("{}", gifts[j]);
            }
        }        println!(" ");

        
        index += 1;
    }

    // for _i in 0..11 {
    //     println!("{first_line}");
    //     if _i == 0 {
    //         println!("{}", gifts[0]);
    //     }
    //     else {
    //         for _j in (0.._i+1).rev() {
    //             if _j == 0 {
    //                 println!("and {}", gifts[_j]);
    //             }
    //             else {
    //                 println!("{}", gifts[_j]);
    //             }
    //         }
    //     }
    //     println!(" ");
    // }
}
