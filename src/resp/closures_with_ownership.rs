fn main() {
    // * En este ejemplo, los valores enteros (que se almacenan en la memoria stack), al implementar el trait Copy, la variable number no pierde ownership, por lo que se puede usar y asignar a cuantas variables sea necesario.
    let number = 13;
    let capture_number = || number;
    let a = capture_number();
    let b = capture_number();

    // * Como ejemplo, se usan todas las variables a las que se asigno la closure y la variable original para mostrar que no se pierde ownership.
    println!("{a} {b} {number}");

    // * Al contrario con los strings (que se almacenan en la memoria heap), no implementan el trait Copy, por lo que al usar el valor en una closure, la variable first_name pierde ownership, por lo que el lifetime del valor termina al finalizar la closure.
    let first_name = String::from("Nenuco");

    // * En este ejemplo se retorna por defecto, la closure no se llama, pero como recibe como parametro el valor de la variable, el lifetime termina aqui.
    // let capture_string = || first_name;
    // println!("{first_name}");

    // * Si la closure fuera llamada, el valor seria asignado a la variable definida, por lo que solo podria ser llamada una vez.
    // let capture_string = || first_name;
    // let owner = capture_string();
    
    // * El valor de la closure lo recibe owner, y el lifetime de esta misma termina al final de la funcion main, sin embargo, la variable first_name al ya no ser dueña del string, se queda inservible.
    // println!("{owner}");
    // println!("{owner}");
    // println!("{first_name}");
    
    // * Asi mismo, si se intenta realizar el llamado de la closure mas veces, mostrar un error, puesto que el lifetime de la funcion termina en su primera invocacion.
    // capture_string();
    
    // * De igual manera, si se declarara la asignacion dentro del cuerpo del closure, se asignara a una variable, el lifetime del valor termina dentro del cuerpo del closure.
    let capture_string = || {
        let person = first_name;
        println!("{person}");
    };
    capture_string();

    // * Siguiendo el ejemplo anterior, el lifetime del valor de la variable first_name termina dentro del cuerpo de la closure, por lo que es imposible volver a llamar a la funcion 
    // capture_string();
}
