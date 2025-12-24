use std::fs;

fn read_lines(filename: &str) -> Vec<String> {
    fs::read_to_string(filename)
        .unwrap()  // panic on possible file-reading errors
        .lines()  // split the string into an iterator of string slices
        .map(String::from)  // make each slice into a string
        .collect()  // gather them together into a vector
}

fn main(){
    let file_path = "./../input.txt";
    let lines = read_lines(file_path);

    let mut zeros = 0;

    let mut position = 50;
    let mut new_position: i8;

    for line in lines {
        let firstchar = line.chars().nth(0).unwrap();

        let mut iter = line.char_indices();

        let (first_index, _) = iter.nth(1).unwrap();

        let substring = &line[first_index..];

        let mut newzeros = 0;
        
        if firstchar == 'L' {
            // turn left
            if position == 0 {
                // if the dial is currently at zero, bias the newzeros count to -1 to cancel the +1 we add later
                newzeros = -1;
            }

            position -= substring.parse::<i32>().unwrap();
            //println!("turning left, ne wpos {}", position);
        } else if firstchar == 'R' {
            // turn right
            position += substring.parse::<i32>().unwrap();
        } else {
            panic!("Unexpected direction character: {}", firstchar);
        }

        

        
        if position >99 {
            // did we pass zero? yes. how many times?
            newzeros += position / 100;
            position = position.rem_euclid(100);
        } else if position < 0 {
            // did we pass zero in the other direction? how many times?
            // +1 for the first time we pass zero
            newzeros += (position / 100).abs() + 1;
            // println!("neg pos: {}", position);
            position =  position.rem_euclid(100);
        } else if position == 0 {
            newzeros += 1;
        }

        zeros += newzeros;

        println!("line: {}, position: {}, zeros: {}, total_zeros: {}", line, position, newzeros, zeros);

    }

}