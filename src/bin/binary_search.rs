use std::time::Instant;

fn main() {
    let mut list: Vec<i32> = Vec::new();

    for numero in 0..100_000_000 {
        list.push(numero);
    }

    let now_binary_search: Instant = Instant::now();

    let item: i32 = 50_000_000;

    let result: Option<usize> = binary_search(&list, item);

    let elapsed_time_binary_search: std::time::Duration = now_binary_search.elapsed();

    let now_loop_search: Instant = Instant::now();

    for ele in &list {
        if *ele == item {
            break;
        }
    }

    let elapsed_time_loop_search = now_loop_search.elapsed();

    println!("List size {}", list.len());
    println!("[Binary search] execution time {:?}", elapsed_time_binary_search);
    println!("[Loop search] execution time {:?}", elapsed_time_loop_search);

    match result {
        Some(index) => {
            println!("Found index {} for item {}", index, list[index]);
        },
        None => {
            println!("Item not found");
        }
    }
}

fn binary_search(list: &Vec<i32>, item: i32) -> Option<usize> {
    let mut start: usize = 0;
    let mut end: usize = list.len() - 1;

    let mut middle: usize;

    while end >= start {
        middle = (start + end) / 2;

        let found: i32 = list[middle];

        if found == item { // found is the item
            return Some(middle);
        } else if found > item { // found is bigger than the item
            end = middle - 1;
        } else { // found is smaller than the item
            start = middle + 1;
        }
    }

    return None;
}