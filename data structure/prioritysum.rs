//存在しない値をpopすると壊れる
use std::cmp::*;
type T = i64;
pub struct PrioritySum{
    high: BinaryHeap<Reverse<T>>,
    low: BinaryHeap<T>,
    degh: BinaryHeap<Reverse<T>>,
    dow: BinaryHeap<T>,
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
            K: 0,
            Sum: 0,
        }
    }

    fn modify(&mut self){
        while self.high.len() < self.K+self.degh.len() && !self.low.is_empty(){
            let t = self.low.pop().unwrap();
            if !self.dow.is_empty() && t == *self.dow.peek().unwrap(){self.dow.pop();}
            else{self.high.push(Reverse(t)); self.Sum += t;}
        }
        while self.high.len() > self.K+self.degh.len(){
            let Reverse(t) = self.high.pop().unwrap();
            if !self.degh.is_empty() && Reverse(t) == *self.degh.peek().unwrap(){self.degh.pop();}
            else{self.low.push(t); self.Sum -= t;}
        }
        while !self.high.is_empty() && !self.degh.is_empty() && self.high.peek().unwrap() == self.degh.peek().unwrap(){
            self.high.pop(); self.degh.pop();
        }                                         
    }

    pub fn set_k(&mut self, k:usize){self.K = k; self.modify();}
    pub fn push(&mut self, x:T){self.high.push(Reverse(x)); self.Sum += x; self.modify();}
    pub fn pop(&mut self, x:T){
        if !self.high.is_empty(){
            let Reverse(t) = *self.high.peek().unwrap();
            if x == t{self.Sum -= x; self.high.pop();}
            else if x > t{self.Sum -= x; self.degh.push(Reverse(x));}
            else{self.dow.push(x);}
        }else{self.dow.push(x);}
        self.modify();
    }
    pub fn sum(&self) -> T{self.Sum}
}
