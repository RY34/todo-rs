use std::io;


struct Task {
    index: u32,
    name: String,
    description: String,
}

struct TaskList {
    list: Vec<Task>,
}

impl TaskList {
    fn add(&mut self, task : Task) {
        self.list.push(task);
    }
}

fn main() {
    let mut main_task_list = TaskList {
        list: Vec::new()
    };
    println!("Hello! Type name for your new task!");
    let mut name_t = String::new();

    io::stdin()
        .read_line(&mut name_t)
        .expect("Failed to read line");
    
    let task = Task {
        index: 0,
        name: name_t,
        description: String::new()
    };
    
    main_task_list.add(task);
    println!("Name of your task: {}", main_task_list.list[0].name);
    println!("Index of your task: {}", main_task_list.list[0].index);
    println!("Description of your task: {}", main_task_list.list[0].description);
}
