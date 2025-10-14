use std::io;

struct Task {
    name: String,
    description: String,
}

struct TaskList {
    list: Vec<Task>,
}

impl TaskList {
    fn add(&mut self, task: Task) {
        self.list.push(task);
    }
    fn show(&self, index: usize) {
        if &self.list.len() > &index {
            println!("Name of your task: {}", self.list[index].name);
            println!("Description of your task: {}", self.list[index].description);
        } else {
            println!("Task with given index does not exist.")
        }
    }
}

fn main() {
    let mut main_task_list = TaskList { list: Vec::new() };
    let mut cmd = String::new();

    loop {
        println!("Hello! Use one of three commands: add, show, exit");
        io::stdin()
            .read_line(&mut cmd)
            .expect("Failed to read line");
        cmd = String::from(cmd.trim());
        if cmd.as_str() == "add" {
            println!("Type name for your new task!");
            let mut name_t = String::new();
            let mut desc_t = String::new();

            io::stdin()
                .read_line(&mut name_t)
                .expect("Failed to read line");

            println!("Now, write a description for your new task!");

            io::stdin()
                .read_line(&mut desc_t)
                .expect("Failed to read line");

            let task = Task {
                name: name_t,
                description: desc_t,
            };
            main_task_list.add(task);
        } else if cmd == "show" {
            let mut index = String::new();
            io::stdin()
                .read_line(&mut index)
                .expect("Failed to read line.");
            index = index.trim().to_string();
            let index_n;
            match index.parse::<f64>() {
                Ok(_) => {
                    index_n = usize::from_str_radix(&index, 10).expect("Err");
                    main_task_list.show(index_n)
                }
                Err(_) => println!("Not a number"),
            }
        } else if cmd == "exit" {
            break;
        }
        cmd = "".to_string();
    }
}
