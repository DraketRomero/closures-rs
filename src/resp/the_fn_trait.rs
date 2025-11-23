// * En el siguiente ejemplo se muestra como se implementa el Fn Trait, indica que la funcion recibe una closure que es del tipo generico F, y toda closure que se mande debe de implementar el trait Fn. Este tipo de closures no toma ownership ni tampoco usa referencias mutables, puede ejecutarse N veces
// fn execute_thrice<F>(procedure: F)
// where
//     F: Fn()
// {
//     procedure();
//     procedure();
//     procedure();
// }

// fn main() {
//     let closure = || {
//         println!("I'm the boss");
//     };
//     execute_thrice(closure);
// }


// * En este ejemplo donde el compilador infiere que la closure es de tipo FnOnce, esto es porque el cambio de ownership se realiza en una sola operacion. Al hacer esta operacion, nos marcara error de tipado puesto que espera una closure que implemente Fn, no FnOnce.
// fn execute_thrice<F>(procedure: F)
// where
//     F: Fn(),
// {
//     procedure();
//     procedure();
//     procedure();
// }

// fn main() {
//     let bosses = vec!["Diego"];
//     let closure = || {
//         let employees = bosses;
//     };

//     execute_thrice(closure);
// }


// * Al cambiar el tipo de operacion dentro de la closure, por una donde se realice la mutacion de los valores de una variable, el trait que implementa la closure cambia a FnMut. Por lo que si modificamos el generico en la funcion, debemos modificar la inmutabilidad en el parametro,
fn execute_thrice<F>(mut procedure: F)
where
    F: FnMut(),
{
    procedure();
    procedure();
    procedure();
}

fn main() {
    let mut bosses = vec!["Diego"];
    let closure = || {
        bosses.push("Nenuquito");
    };

    execute_thrice(closure);
}
