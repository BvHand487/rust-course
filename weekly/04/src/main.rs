use std::fmt::Display;

trait Collection<T> {
    fn push(&mut self, item: T);
    fn pop(&mut self) -> Option<T>;
    fn is_empty(&self) -> bool;
    fn len(&self) -> usize;

    fn index(&self, idx: usize) -> &T; // изпозвам само за принтирането, но няма да работи за например linked list
}

struct Stack<T> {
    data: Vec<T>,
}

impl<T> Stack<T> {
    fn new() -> Self {
        Self { data: Vec::new() }
    }
}

impl<T> Collection<T> for Stack<T> {
    fn push(&mut self, item: T) {
        self.data.push(item);
    }

    fn pop(&mut self) -> Option<T> {
        self.data.pop()
    }

    fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    fn len(&self) -> usize {
        self.data.len()
    }

    // за принтирането
    fn index(&self, index: usize) -> &T {
        &self.data[index]
    }
}

struct Queue<T> {
    data: Vec<T>,
}

impl<T> Queue<T> {
    fn new() -> Self {
        Self { data: Vec::new() }
    }
}

impl<T> Collection<T> for Queue<T> {
    fn push(&mut self, item: T) {
        self.data.push(item);
    }

    fn pop(&mut self) -> Option<T> {
        if !self.data.is_empty() {
            Some(self.data.remove(0))
        } else {
            None
        }
    }

    fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    fn len(&self) -> usize {
        self.data.len()
    }

    // за принтирането
    fn index(&self, index: usize) -> &T {
        &self.data[index]
    }
}

struct Deque<T> {
    data: Vec<T>,
}

impl<T> Deque<T> {
    fn new() -> Self {
        Self { data: Vec::new() }
    }

    fn push_front(&mut self, item: T) {
        self.data.insert(0, item);
    }

    fn push_back(&mut self, item: T) {
        self.data.push(item);
    }

    fn pop_front(&mut self) -> Option<T> {
        if !self.data.is_empty() {
            Some(self.data.remove(0))
        } else {
            None
        }
    }

    fn pop_back(&mut self) -> Option<T> {
        self.data.pop()
    }
}

// по подразбиране, съм направил push = push_back, pop = pop_back - като стек
impl<T> Collection<T> for Deque<T> {
    fn push(&mut self, item: T) {
        self.push_back(item);
    }

    fn pop(&mut self) -> Option<T> {
        self.pop_back()
    }

    fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    fn len(&self) -> usize {
        self.data.len()
    }

    // за принтирането
    fn index(&self, index: usize) -> &T {
        &self.data[index]
    }
}

fn print_collection<C, T>(collection: &C)
where
    C: Collection<T>,
    T: Display,
{
    print!("[ ");

    for i in 0..collection.len() {
        print!("{} ", collection.index(i));
    }

    println!("]");
}

fn main() {
    {
        let mut stack = Stack::<i32>::new();
        for i in 1..=5 {
            stack.push(i);
        }
        stack.pop();
        stack.pop();
        print_collection(&stack); // 1 2 3
    }

    {
        let mut queue = Queue::<i32>::new();
        for i in 1..=5 {
            queue.push(i);
        }
        queue.pop();
        queue.pop();
        print_collection(&queue); // 3 4 5
    }

    {
        let mut deque = Deque::<i32>::new();
        for i in 1..=5 {
            deque.push(i);
        }
        deque.pop_front();
        deque.pop_back();
        print_collection(&deque); // 2 3 4
    }
}
