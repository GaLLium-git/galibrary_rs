type T = i64;
pub struct PrioritySum{
    high: BinaryHeap<T>,
    low: BinaryHeap<T>,
    sum: T,
}

impl PrioritySum{
    pub fn new() -> Self{
        Self{
            high: BinaryHeap::new(),
            low: BinaryHeap::new(),
            sum: 0,
        }
    }

    fn modify(){

    }
   
}
