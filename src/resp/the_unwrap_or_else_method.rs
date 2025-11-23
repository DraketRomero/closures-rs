// * unwrap_or_else - Este metodo es parte de la enum Option, recibe como parametro una instancia del valor sobre el que se usa y una closure. Esta closure se ejecuta siempre y cuando el valor de la enum sea None, de lo contrario, devuelve el valor de la variante Some.

fn main() {
    // * En este ejemplo, se ejecuta la variante Some, por lo que devuelve en consola "Salami".
    let option = Some("Salami");
    let food = option.unwrap_or_else(|| "Pizza");
    println!("{food}");

    // * En este ejemplo, se ejecuta la variante None, por lo que es obligatorio tipar la variable que lo aloja para indicarle al compilador de Rust que es de tipo Option, y esta vez se ejecuta la closure y devuelve en consola "Pizza".
    let option: Option<&str> = None;
    let food = option.unwrap_or_else(|| "Pizza");
    println!("{food}");

    // * Recordando la particularidad de las closures, podemos hacer uso de variables declaradas fuera de su scope, en este ejemplo se demuestra como es posible implementar un if-else dentro de la closure donde se evalua la variable de tipo bool pizza_fan. Puesto que el valor a evaluar es None, se ejecuta la closure y se evalua la variable pizza_fan, que al ser declarada false, devuelve en consola Hot Pockets.
    let option: Option<&str> = None;
    let pizza_fan = false;
    let food = option.unwrap_or_else(|| if pizza_fan { "Pizza" } else { "Hot Pockets" });
    println!("{food}");


    // * Asi mismo, la closure se puede asignar a una variable y despues enviarla como parametro al metodo, esto es para poder tener mas control sobre el tipado y porque es una recomendacion de la comunidad de desarrolladores de Rust.
    let option = Some("Salami");
    let closure = || "Pizza";
    let food = option.unwrap_or_else(closure);
    println!("{food}");

    let option: Option<&str> = None;
    let pizza_fan = false;
    let closure = || if pizza_fan { "Pizza" } else { "Hot Pockets" };
    let food = option.unwrap_or_else(closure);
    println!("{food}");
}
