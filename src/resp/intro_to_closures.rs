fn main() {
    let multiplier = 5;

    // fn multiply_by(value: i32) -> i32 {
    //     value * multiplier
    // }

    /*
    * La sintaxis de una closure es la siguiente:
    ! let nombre_variable = || -> tipo_de_dato_de_retorno {};
    * Es una variable a la que se le asigna el valor del resultado de la funcion. Seguido del signo igual, siguen 2 pipes ||, este tipo de funciones puede recibir parametros, tantos como sean necesarios. Seguido, el valor de retorno y despues abrimos corchetes y dentro de estos, toda la logica que sea necesaria, al cerrar el ultimo corchete, inmediatamente despues colocamos un ;
    * Como ya se vio en el video anterior, este tipo de funciones permiten hacer uso de variables declaradas fuera del scope de la funcion, dentro del cuerpo de esta funcion.
    *
    * Aunque Rust nos muestre el tipo de dato inferido, no nos permite escribirlo directamente, esto porque implementa un trait llamado Fn, los traits son algo que son procedimientos invocables, algo que se puede llamar o invocar. Aunque las closures implementan el trait Fn al igual que las funciones regulares, no quiere decir que son iguales a una funcion tradicional.
    *
    * Tambien es posible agregar parametros a las closures, estos se colocan entre los pipes, despues del nombre del parametro, debemos agregar el tipo de dato como en una funcion tradicional, por ejemplo: |value: i32|.
    * Se pueden agregar cuantos paramtros sean necesarios.
    */
    let multiply_by = |value: i32| -> i32 {
        return value * multiplier;
    };

    println!("{}", multiply_by(5));

    let product = |a: i32, b: i32| -> i32 {
        println!("Calculating product for you");

        return a * b;
    };

    println!("{}", product(3, 10));
    println!("{}", product(5, 8));
}
