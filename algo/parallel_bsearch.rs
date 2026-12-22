fn parallelbsearch(len:usize, Q:usize, init:impl Fn(), operate:impl Fn(usize), f:impl Fn(usize)->bool) -> Vec<usize>{
    let mut left = vec![0usize;Q];
    let mut right = vec![len;Q];
    for _ in 0..30{
        let mut check = vec![vec![];len];
        for i in 0..Q{
            if left[i] < right[i]{check[(left[i]+right[i])/2].push(i);}
        }
        
        init();
        for k in 0..len{
            operate(k);
            for &i in check[k].iter(){
                if f(i){right[i] = k;}
                else{left[i] = k+1};
            } 
        }
    }
    left
}   
    
    
    
