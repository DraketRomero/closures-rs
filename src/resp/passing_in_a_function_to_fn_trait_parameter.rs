fn execute_thrice<F>(mut procedure: F)
where
    F: FnMut(),
{
    procedure();
    procedure();
    procedure();
}

// * A pesar de que una closure y una funcion son diferentes en esencia, son similares en ejecucion. Ambas son funciones, son procedimientos que pueden ser llamadas y ejecutan un bloque de codigo. Una funcion cumple la implementacion de los traits genericos Fn.
fn bake_cake() {
    println!("Hello chocolate");
}

fn main() {
    // * Es por ello que una funcion tradicional puede ser enviada como parametro a una que reciba una closure y se ejecutara sin errores.
    execute_thrice(bake_cake);

    // * Asi mismo, funciona para cualquier metodo de una implementacion de cualquier estrutura de codigo, por ejemplo, la instancia de un array vacio.
    let option: Option<Vec<String>> = None;
    let collection = option.unwrap_or_else(Vec::new);

    // * Al visualizar en consola que ocurrio, podemos percatarnos que efectivamente se creo un array vacio.
    println!("{:?}", collection);
}
