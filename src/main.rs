/*
Instructions

+   increment pointed value
-   decrement pointed value
[   begin loop
]   if pointed value == 0 then continue, otherwise jump to matching [
<   data pointer left
>   data pointer right
.   output the byte of pointed value
,   input a byte into pointed (WIP)
*/
use std::io;

fn main() {
    let sample = "
        >++++++++[<+++++++++>-]<.
        >++++[<+++++++>-]<+.
        +++++++..
        +++.
        >>++++++[<+++++++>-]<++.
        ------------.
        >++++++[<+++++++++>-]<+.
        <.
        +++.
        ------.
        --------.
        >>>++++[<++++++++>-]<+.
    ";

    let mut input = String::new();
    println!("Enter your code here, or just press [enter] to see an example:");
    io::stdin().read_line(&mut input).unwrap();
    let mut code = input.trim().to_string();

    input = String::new();
    println!("Enter your input line:");
    io::stdin().read_line(&mut input).unwrap();
    let input_line = input.trim().replace(|c: char| !c.is_ascii(), "").to_string(); // ascii only input

    if code == "" {
        code = sample.to_string();
    }
    let prgm = filter(&code);
    run(&prgm, &input_line);
}

fn filter(code: &str) -> String {
    let n = code.len();
    let mut filtered = String::from("");
    let cmds = ['+', '-', '[', ']', '<', '>', '.', ','];
    for i in 0..n {
        let curr_cmd = code.chars().nth(i).unwrap();
        if cmds.contains(&curr_cmd) {
            filtered.push(curr_cmd);
        } 
    }
    return filtered;
}

fn run(prgm: &str, input_line: &str) {
    let length = prgm.len();
    let mut prgm_ptr = 0;
    let mut data = vec![0];
    let mut data_ptr = 0;
    let mut loop_stk = vec![];
    let mut curr_cmd;
    let inputs: Vec<char> = input_line.chars().collect();
    let input_count = input_line.len();
    let mut input_ptr = 0;
    while prgm_ptr < length {
        curr_cmd = prgm.chars().nth(prgm_ptr).unwrap();
        match curr_cmd {
            '+' => {
                if data[data_ptr] >= 255 {
                    data[data_ptr] = 0;
                } else {
                    data[data_ptr] += 1;
                }
                
            },
            '-' => {
                if data[data_ptr] == 0 {
                    data[data_ptr] = 255;
                } else {
                    data[data_ptr] -= 1;
                }
            },
            '<' => {    // infinite data array: there is no last value, left from [0] stays [0]
                if data_ptr != 0 {
                    data_ptr -= 1;
                }
            },
            '>' => {   // infinite data array: right from the last adds a slot
                data_ptr += 1;
                if data.len() <= data_ptr {
                    data.push(0);
                }
            },
            '.' => print!("{}", data[data_ptr] as u8 as char),
            '[' => loop_stk.push(prgm_ptr),
            ']' => {
                if data[data_ptr] != 0 {
                    prgm_ptr = loop_stk[loop_stk.len() -1];
                } else {
                    loop_stk.pop();
                }
            },
            ',' => {
                if input_ptr >= input_count {
                    data[data_ptr] = 0;
                } else {
                    data[data_ptr] = inputs[input_ptr] as u8;
                    input_ptr += 1;
                }

            },
            _ => todo!() // input to be implemented, either pause at each input or read from a given input str
        }
        prgm_ptr += 1;
    }
}
