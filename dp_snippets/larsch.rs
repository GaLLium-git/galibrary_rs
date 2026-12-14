//N頂点のDAG, l-rのコストf(l,r)
type T = i64;
fn Larsch(N:usize, f:impl Fn(usize,usize)->T) -> Vec<T>{
    let mut min = vec![T::MAX;N]; min[0] = 0; min[N-1] = f(0,N-1);
    let mut arg = vec![0usize;N];
    let score = |l:usize,r:usize| -> T{min[l]+f(l,r)};
    
    fn solve(l:usize, r:usize, min:&mut Vec<T>, arg:&mut Vec<usize>, score:&impl Fn(usize,usize)->T){
        if r == l+1 {return;}
        let m = (l+r)/2;
        for k in arg[l]..=arg[r]{
            (min[m],arg[m]) = (min[m],arg[m]).min((score(k,m),k));
        }
        solve(l,m,min,arg,score);
        for k in l+1..=m{(min[r],arg[r]) = (min[r],arg[r]).min((score(k,r),k));}
        solve(m,r,min,arg,score);
    }
    
    solve(0,N-1,&mut min,&mut arg,&score);
    min
}
