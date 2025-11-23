/*
 * Rust cuenta con una palabra especial llamada "move", que fuerza el movimiento de ownership de valores dentro de una closure incluso cuando la closure no lo haria por defecto. Hay ciertas situaciones donde esta palabra es requerida en Rust, particularmente tratando con programas multihilo.
 */

fn main() {
    let first_name = String::from("Nenuco");
    // let capture_string = || {
    //     println!("{first_name}");
    // };

    // * Agregando la palabra move, se obliga a que se haga una transferencia de ownership dentro de la closure.
    // let capture_string = move || {
    //     println!("{first_name}");
    // };
    // println!("{first_name}");

    // * Lo mismo pasara con todas aquellas variables que se declaren fuera de la closure y se usen dentro de la misma.
    let last_name = String::from("GR");
    let capture_string = move || {
        println!("{first_name} {last_name}");
        return "{first_name} {last_name}";
    };

    // * Una ventaja de esta palabra, es que al haber un cambio de ownership, esta prevalece en la funcion puesto que no se retorna ni se reasigna a otra variable, lo que permite ejecutarla N veces en el codigo.
    // * A este punto, la logica dice que el tipado de la closure seria FnOnce, sin embargo es Fn, y esto es porque a pesar de que hay un cambio de ownership, el valor no se consumio, permanece dentro de la funcion. Para forzar que la closure consuma la propiedad del valor, se puede obligar a hacerlo con la funcion drop o simplemente retornandolo y guardarlo en otra variable.
    capture_string();
    capture_string();
    capture_string();
    // println!("{first_name} {last_name}");
}
