fn main() {
    // You can optionally experiment here.
    //
    //

    let s = String::from("Hi Dmitry!!!");

    let strslice = &s[3..s.len()];

    println!("strslice {}", strslice);

    let a = [1, 2, 3, 4, 5];

    // TODO: Get a slice called `nice_slice` out of the array `a` so that the test passes.
    // let nice_slice = ???\
    let nice_slice = &a[1..3];

    for element in nice_slice {
      println!("i = {element}")
    }
}


#[cfg(test)]
mod tests {
    #[test]
    fn slice_out_of_array() {
        let a = [1, 2, 3, 4, 5];

        // TODO: Get a slice called `nice_slice` out of the array `a` so that the test passes.
        // let nice_slice = ???\
        let nice_slice = &a[1..4];

        assert_eq!([2, 3, 4], nice_slice);
    }
}
