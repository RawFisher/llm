use std::env;

fn train(_model: &String) {
    todo!()
}

fn infer(_model: &String) {
    todo!()
}

fn help() {
    println!("usage: llm [train, infer] model_weight_path")
}

fn main() {
    let args: Vec<String> = env::args().collect();
    match args.as_slice() {
        [_, cmd, model] => match cmd.as_str() {
            "train" => train(model),
            "infer" => infer(model),
            _ => help(),
        }
        _ => help(),
    }
}
