use std::fs;

fn read_lines(filename: &str) -> Vec<String> {
    fs::read_to_string(filename)
        .unwrap()  // panic on possible file-reading errors
        .lines()  // split the string into an iterator of string slices
        .map(String::from)  // make each slice into a string
        .collect()  // gather them together into a vector
}

fn main(){
    let file_path = "input.txt";
    let lines = read_lines(file_path);

    let mut zeros = 0;

    let mut position = 50;

    for line in lines {
        let firstchar = line.chars().nth(0).unwrap();

        let mut iter = line.char_indices();

        let (first_index, _) = iter.nth(1).unwrap();

        let substring = &line[first_index..];
        
        if firstchar == 'L' {
            // turn left
            position -= substring.parse::<i32>().unwrap();
        } else if firstchar == 'R' {
            // turn right
            position += substring.parse::<i32>().unwrap();
        } else {
            panic!("Unexpected direction character: {}", firstchar);
        }

        let mut newzeros = 0;

        // did we pass zero? yes. how many timew?
        if position >99 {
            newzeros += position / 100;
            position = position.rem_euclid(100);
        } else if position < 0 {
            newzeros += (position / 100).abs();
            position =  position.rem_euclid(100);
        }

        

        if position == 0 {
            newzeros += 1;
        }

        zeros += newzeros;

        println!("line: {}, position: {}, zeros: {}", line, position, newzeros);

    }
    println!("n zeros: {}", zeros);

}