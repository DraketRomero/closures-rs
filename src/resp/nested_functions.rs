/*
 * Closure - Es una funcion que no tiene nombre. A veces es llamada funciones anonimas o lambda. Son parte de un paradigma de programacion llamado "Programacion funcional".
 * Este paradigma trata una funcion como cualquier otro valor en un programa.
 */

fn main() {
    // * Rust no permite hacer uso de variables dentro de funciones que esten declaradas fuera del cuerpo de esas funciones, marcaria un error de "entorno dinamico". Para arreglar este error, entran en uso de las closures, que permiten hacer los llamados a funciones que se encuentren fuera del cuerpo de funciones, a esto se le llama "called capturing".
    let multiplier = 5;

    fn multiply_by(value: i32) -> i32 {
        return value * multiplier;
    }

    println!("{}", multiply_by(5));
}
