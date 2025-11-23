fn main() {
    let multiplier = 5;
    let multiply_by = |value| value * multiplier;
    println!("{}", multiply_by(5 as u8));

    let numbers = vec![4, 8, 15, 16, 23, 42];
    println!("{:?}", numbers);
    

    // * En este ejemplo, el compilador infiere que el tipo de dato de la varible print_numbers es la closure Fn, puesto que no se esta realizando ninguna modificacion al array original, ademas de que el macro println! recibe como parametro una referencia inmutable, criterios que cumplen el trait Fn.
    let print_numbers = || println!("{:?}", numbers);

    // * La funcion no tiene transferencia de ownership, por lo que se puede llamar varias veces
    print_numbers();
    print_numbers();
    print_numbers();
    
    // * Y despues se vuelve a imprimir el array para demostrar que sigue estando disponible.
    println!("{:?}", numbers);
}
