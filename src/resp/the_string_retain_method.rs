

fn main() {
    let mut game_console = String::from("Playstation");

    // * El metodo retain recibe como parametro una closure, que debe implementar el trait FnMute, la cual permite mutar aquellas variables que se usen dentro de esta, para ello estas variables deben ser mutables. Esta misma closure, recibe como parametro el caracter sobre la iteracion del String sobre el que se aplica y devuelve un valor bool, que permite indicar al metodo retain si se debe mantener el caracter evaluado o no, lo que permite mutar el String sobre el que se usa el metodo.
    // game_console.retain(|character| character != 'a');
    // println!("{}", game_console);


    // * Asi mismo, como en ejemplos anteriores, se puede declarar en una variable independiente la closure y despues enviarla como parametro al metodo.
    // let closure = |character| character != 'a';
    // game_console.retain(closure);
    // println!("{}", game_console);


    // * Ademas, podemos ampliar la logica capturando los valores que no cumplan la condicion y pudiendo incorporandolos en un nuevo string.
    let mut deleted_characters = String::new();
    let closure = |character| {
        let is_not_a = character != 'a';

        if is_not_a {
            true
        } else {
            deleted_characters.push(character);
            false
        }
    };
    game_console.retain(closure);
    println!("{}", game_console);
    println!("{}", deleted_characters);
}
