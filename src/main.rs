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


fn main() {
    let code = "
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
    let prgm = filter(code);
    println!("{}", prgm);
    // run();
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

// fn run(prgm: &str) {
//     let length = prgm.len();
//     let mut prgm_ptr = 0;
//     let mut data = vec![0];
//     let loop_stk = vec![];
// }