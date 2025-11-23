fn main() {
    // let numbers = vec![4, 8, 15, 16, 23, 42];
    
    // * Para hacer uso de las closures mutables (fnMut), primero debemos hacer mutable la variable sobre la que queremos hacer uso.  
    let mut numbers = vec![4, 8, 15, 16, 23, 42];

    // * El compilador de Rust infiere que el tipo de dato de la variable add_number es del segundo trait FnMut, esto lo realiza a traves de lo que se realiza en el cuerpo de la closure, que es modificar un array a traves de una referencia mutable.
    // let add_number = || numbers.push(100);
    
    // * Al momento de hacer la invocacion de la closure, nos muestra un error que indica que la variable add_number tambien debe de ser mutable, esto porque implementa el trait FnMut, lo que indica que la variable debe tener esta caracteristica.
    // let mut add_number = || numbers.push(100);

    // * Recordando un poco las reglas de ownership, una referencia inmutable no puede convivir al mismo tiempo con una mutable, nos marcara un error si queremos realizar un println! despues de la declaracion de una closure mutable, esto porque desde la declaracion hasta la ultima invocacion de esta closure el lifetime de esta activo . 
    // let mut add_number = || numbers.push(100);
    // println!("{:?}", numbers);

    let mut add_number = || numbers.push(100);
    add_number();
    add_number();

    // * Es por ello que a este punto si es posible realizar un println!, porque la ultima llamada a la closure fue en la linea anterior.
    println!("{:?}", numbers);
}
