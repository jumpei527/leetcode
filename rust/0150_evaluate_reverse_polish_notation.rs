impl Solution {
    pub fn eval_rpn(tokens: Vec<String>) -> i32 {
        let mut stack = Vec::new();

        for token in tokens {
            match token.as_str() {
                "+" | "-" | "*" | "/" => {
                    let first = stack.pop().unwrap();
                    let second = stack.pop().unwrap();

                    let result = match token.as_str() {
                        "+" => second + first,
                        "-" => second - first,
                        "*" => second * first,
                        "/" => second / first,
                        _ => unreachable!(),
                    };
                    stack.push(result);
                }

                _ => {
                    let num = token.parse::<i32>().unwrap();
                    stack.push(num);
                }
            }
        }

        stack.pop().unwrap()
    }
}
