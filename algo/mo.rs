fn mo(N:usize,Q:usize,query:Vec<usize,usize>, add:impl FnMut(usize),del:impl FnMut(usize),calc:impl FnMut(usize)){
    let B = (((N as f64)*(1.5f64/(Q as f64)).sqrt()) as usize).max(1);
    let mut ord:Vec<(usize,usize,usize)> = (0..Q).map(|i| (query[i].0,query[i].1,i)).collect();
    ord.sort_by_key(|&(l,r,_)| (l/B,if (l/B)&1 == 0{r} else{usize::MAX-r}));
    let (mut nl, mut nr) = (0,0);
    //[l,r)
    for &(l,r,i) in ord.iter(){
        while nl > l{nl -= 1;add(nl);}
        while nr < r{add(nr);nr += 1;}
        while nl < l{del(nl);nl += 1;}
        while nr > r{nr -= 1;del(nr);}
        calc(i);
    }
}
