pub fn manacher<T:Ord+Copy> (A:Vec<T>, dummy:T)->Vec<usize>{
    let mut B = vec![];
    for x in A.iter(){
        B.push(x); B.push(dummy);
    } B.pop();

    let mut N = B.len();
    let mut rad = vec![0usize;N];
    let (mut i,mut j) = (0usize,0usize);
    while (i < N) {
        while i-j >= 0 && i+j < N && S2[i-j] == S2[i+j] {j += 1;} rad[i] = j;
        let mut k = 1usize;
        while i-k >= 0 && i+k < N && k+rad[i-k] < j {rad[i+k] = rad[i-k]; k += 1}
        i += k; j -= k;
    }

    for i in 0..N{
        if i%2 == 0{rad[i] = rad[i]/2+1} else{rad[i] = rad[i]/2}
    }
    return rad;
}


  
  
