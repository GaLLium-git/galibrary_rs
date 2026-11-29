pub fn manacher<T:Ord+Copy> (A:&Vec<T>, dummy:T) -> (Vec<usize>,Vec<usize>){
    let mut B = vec![];
    for x in A.iter(){
        B.push(*x); B.push(dummy);
    } B.pop();

    let mut N = B.len();
    let mut rad = vec![0usize;N];
    let (mut i,mut j) = (0usize,0usize);
    while i < N{
        while (i >= j) && (i+j < N) && (B[i-j] == B[i+j]) {j += 1;}
        rad[i] = j;
        let mut k = 1usize;
        while i >= k && i+k < N && k+rad[i-k] < j {rad[i+k] = rad[i-k]; k += 1}
        i += k; j -= k;
    }
    
    let mut odd = vec![]; 
    let mut even = vec![];
    for i in 0..N{
        if i%2 == 0 {odd.push((rad[i]+1)/2);} else {even.push(rad[i]/2);}
    }
    return (odd,even);
}


  
  
