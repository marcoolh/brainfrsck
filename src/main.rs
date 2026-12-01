/*
Instructions

+   increment pointed value
-   decrement pointed value
[   begin loop
]   if pointed value == 0 then continue, otherwise jump to matching [
<   data pointer left
>   data pointer right
.   output the byte of pointed value
,   input a byte into pointed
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
    println!("Enter your code here, or just press [enter] to see an example:");
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let mut code = input.trim().to_string();
    if code == "" {
        code = sample.to_string();
        println!("Sample code:");
        println!("{}", code);
    }
    let prgm = filter(&code);
    run(&prgm);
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

fn run(prgm: &str) {
    let length = prgm.len();
    let mut prgm_ptr = 0;
    let mut data = vec![0];
    let mut data_ptr = 0;
    let mut loop_stk = vec![];
    let mut curr_cmd;
    while prgm_ptr < length {
        curr_cmd = prgm.chars().nth(prgm_ptr).unwrap();
        match curr_cmd {
            '+' => data[data_ptr] += 1,
            '-' => data[data_ptr] -= 1,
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
            _ => todo!() // input to be implemented, either pause at each input or read from a given input str
        }
        prgm_ptr += 1;
    }
}
