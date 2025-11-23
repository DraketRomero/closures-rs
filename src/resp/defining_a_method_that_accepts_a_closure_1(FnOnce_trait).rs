use std::io::stdin;

#[derive(Debug)]
struct Vault {
    password: String,
    treasure: String,
}

impl Vault {
    // * Esta funcion implementara los traits necesarios para que el parametro procedure ejecute una closure y devuelva el valor de tipo String contenido dentro de la variante Some, ya que devuelve un Option de tipo String.

    /*
     * Existen 3 formas de tipar el generico que indica el tipo de la closure:
     * 1.- Con la palabra where, despues del tipado que indica el valor del retorno. En esta version, indicamos que es de tipo FnOnce y esa closure devuelve un valor de tipo String.
     */
    // fn unlock<F>(self, procedure: F) -> Option<String>
    // where
    //     F: FnOnce() -> String,
    // {
    //     let user_password = procedure();

    //     if user_password == self.password {
    //         Some(self.treasure)
    //     } else {
    //         None
    //     }
    // }

    // * 2.- Entre los corchetes angulares, usando la misma sintaxis que en where
    // fn unlock<F: FnOnce() -> String>(self, procedure: F) -> Option<String>
    // {
    //     let user_password = procedure();

    //     if user_password == self.password {
    //         Some(self.treasure)
    //     } else {
    //         None
    //     }
    // }

    // * 3.- Usando la que Rust nos muestra en cuando infiere el tipo
    fn unlock(self, procedure: impl FnOnce() -> String) -> Option<String>
    {
        let user_password = procedure();

        if user_password == self.password {
            Some(self.treasure)
        } else {
            None
        }
    }
}

fn main() {
    let vault = Vault {
        password: String::from("topsecret"),
        treasure: String::from("Gold")
    };

    let hack = || {
        let mut user_input = String::new();
        println!("Please provide a password to crack the vault");
        stdin().read_line(&mut user_input);
        user_input.trim().to_string()
    };

    // * Codigo original del curso
    // let extraction = vault.unlock(hack);
    // println!("{:?}", extraction);
    
    // * Codigo agregado por mi
    let extraction = match vault.unlock(hack) {
        Some(treasure_type) => format!("Congrats! You've got the treasure: {}", treasure_type),
        None => format!("Sorry! You haven't got the treasure")
    };
    
    println!("{}", extraction);    
}
