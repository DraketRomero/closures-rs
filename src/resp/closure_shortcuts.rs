fn main() {
    // let multiply_by = || -> i32 {
    //     return 5;
    // };
    
    // * Una de las caracteristicas que tambien se pueden aplicar a una lambda es el return implicito con en las funciones tradicionales. P/E:
    let multiply_by = || -> i32 { 5 };
    
    // * Otra caracteristica unica de las lambdas, es que se puede omitir los corchetes {}, ya que al ser un unico valor, se indica que es el que se esta retornando.
    let multiply_by = || 5;
    
    // * Tambien las lambdas tienen la caracteristica de poder indicarle a Rust que trate el valor de reetorno como un tipo de dato especial, es decir, tipar el dato de retorno con otro distinto al inferido. P/E:
    let multiply_by = || 5 as u8; 
    println!("{}", multiply_by());
    
    let multiplier = 5;
    
    // * En este otro ejemplo, podemos incluso remover el tipado del parametro y aunque Rust no pueda inferir el tipo de dato, este lo identificara en la primera llamada a la funcion.
    // let multiply_by = |value: i32| value * multiplier;
    let multiply_by = |value| value * multiplier;
    // println!("{}", multiply_by(5));
    
    // * Asi mismo, podemos definir sobre el argumento como debe ser tratado el valor que le pasamos, pero este sera el tipo definido en la primera invocacion de la funcion P/E:
    println!("{}", multiply_by(5 as u8));

    // * Por ejemplo, en la siguiente funcion, el primer valor que infiere el compilador es &str, si despues intento asignarle un 5, me marcara error de tipos incompatibles.
    let mirror = |value| value;
    println!("{}", mirror("Why"));
    // println!("{}", mirror(5));

    // * Y lo mismo pasara si lo hago al reves, el primer valor que infiere el compilador es i32, si despues intento asignarle un "Why", me marcara error de tipos incompatibles.
    let mirror = |value| value;
    println!("{}", mirror(5));
    // println!("{}", mirror("Why"));
}
