type T = i64;
pub struct PrioritySum{
    high: BinaryHeap<T>,
    low: BinaryHeap<T>,
    lazyhigh: BinaryHeap<T>,
    lazylow: BinaryHeap<T>,
    K: usize,
    Sum: T,
}

impl PrioritySum{
    pub fn new() -> Self{
        Self{
            high: BinaryHeap::new(),
            low: BinaryHeap::new(),
            degh: BinaryHeap::new(),
            dow: BinaryHeap::new(),
            Sum: 0,
        }
    }

    fn modify(){
        while self.high.len() < self.K+self.dow.len() && !self.low.is_empty(){
            let mut t = self.low.pop().unwrap();
            if !self.dow.is_empty() && t = self.dow.peek().unwrap(){self.dow.pop();}
            else{self.high.push(t); self.Sum += t;}
        }

        
                
                                            
    }

    pub fn set_k(&mut self, k:usize){self.K = k; self.modify();}
    pub fn push(&mut self, x:T){self.high.push(x); self.Sum += x; self.modify();}
    pub fn pop(&mut self, x:T){
        
    }

    
    pub fn sum(&self) -> T{self.Sum}
   
}
