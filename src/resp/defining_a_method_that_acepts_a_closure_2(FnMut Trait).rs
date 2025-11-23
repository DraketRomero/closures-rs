#[derive(Debug)]
struct Location {
    name: String,
    treasure: u32
}

// * En esta struct es oblidatorio definir el lifetime generico, puesto que en el campo locations esta almacenando una referencia a una coleccion de structs, por lo que esta struct vivira hasta que el lifetime de Location termine.
struct Map<'a> {
    locations: &'a [Location],
}

// * Cuando se implementa una struct que incorpore una anotacion lifetime, es obligatorio definirla tambien en la implementacion, puesto que esta se vuelve parte de la struct.
impl<'a> Map<'a> {

    // * En este metodo, se declara que se recibira una closure del tipo F, generico que indica que sera una closure que implemente el trait FnMut. En otras palabras, sera una closure que tomara una referencia mutable de las variables usadas dentro de ella para aquellas variables que se encuentren fuera de su scope y podremos modificar los valores de estas variables, ademas de que permitira que la closure se ejecute multiples veces.
    fn explore<F>(&self, mut action: F) 
    where 
        F: FnMut(&Location),
    {
        let final_index = self.locations.len() - 1;
        let mut current_index = 0;
        while current_index <= final_index {
            let current_location = &self.locations[current_index];
            action(current_location);
            current_index += 1;
        }
    }
}

fn main() {
    let locations = [
        Location {
            name: String::from("Enchanted Forest"),
            treasure: 5,
        },
        Location {
            name: String::from("Mystic Mountain"),
            treasure: 10
        }
    ];

    let map = Map {
        locations: &locations
    };

    let mut total_treasures = 0;

    // * La ventaja de que sea un metodo de tipo FnMute, es que se puede usar mas de una vez con logicas diferentes.
    map.explore(|location| {
        total_treasures += location.treasure;
    });

    println!("Total treasures collected: {}", total_treasures);

    let mut location_names: Vec<String> = Vec::new();

    map.explore(|location| location_names.push(location.name.clone()));

    println!("{:?}", location_names);
}
