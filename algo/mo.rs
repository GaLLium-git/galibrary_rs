fn mo(N:usize,Q:usize,query:Vec<usize,usize>, add:impl FnMut(usize),del:impl FnMut(usize),calc:impl FnMut(usize)){
    let B = ((1.5f64*(N as f64)/(Q as f64)).sqrt() as i64).max(1);
    query.sort_by_key(|&(l,r,_)| (l/B,if l&1 == 0{r} else{usize::MAX-r});
    let (mut nl, mut nr) = (0,0);
    //[l,r)
    for (i,&(l,r)) in query.iter().enumerate(){
        while nl > l{nl -= 1;add(nl);}
        while nr < r{add(nr);nr += 1;}
        while nl < l{del(nl);nl += 1;}
        while nr > r{nr -= 1;del(nr);}
        calc(i);
    }
}
