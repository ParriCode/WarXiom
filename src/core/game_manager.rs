use crate::core::nation::Nation;
use crate::core::world::World;
use crate::hex::Hex;
use crate::{WorldManager, core::world_manager};


#[derive(PartialEq)]
enum GameState{
    Default, 
    InitGame 

}

pub struct GameManager {
    world_manager: WorldManager,
    players: u32,
    selected_hex: Option<Hex>,
    game_state: GameState,
}

impl GameManager {
    ///Creación del mundo y del WorldManager
    /// La información necesaria para la creación de una partida es la siguiente:
    ///  1. Número de jugadores
    pub fn new(players: u32) -> Self {
        //iniciar partida
        let world_manager = WorldManager::new();
        Self {
            world_manager,
            players,
            selected_hex: None,
            game_state: GameState::InitGame
        }
    }

    pub fn init_game(&mut self){
        if self.game_state == GameState::Default {
            self.game_state = GameState::InitGame;
        }else{
            
        }
    }


    /// Función que corre los turnos de juego
    /// 1. Iniciar partida (iniciada en el main)
    ///
    ///
    pub fn running(&self) {
        match self.game_state {
            GameState::Default => {},
            GameState::InitGame => {
                /// 1. , mandar mensaje de que se va a comenzar con la colocación
                /// 2. Ir uno por uno con la colocación 
                /// 
                /// Esto va de esta forma 
                /// Se va a dfinicir una funciín que sea gameState , el drawing va a leer dicho estado y lo va a representar
                /// Entonces los mensajes estarán guardados en un buffer aquí , con "jugador: menssage" , esto luego será leido por wl drawer
                /// Este calse nunca dará una orden, solo cambiará el estado el cual será leido
                println!("Aquí lo que haría sería esperar a que el jugador ponga sus ciudades , entonces cambiará el estado")

                //Aquí al final lo que hace es cambiar el estado , a lo mejor habrá que crear una clase que sea de comunicación 
                // Intentaré ademaś eliminar la clase world manager , porque realmente no sirva para una mierda
                
            }
        }


    }

    pub fn set_selected_hex(&mut self, hex: Hex) {
        self.selected_hex = Some(hex);
    }

    pub fn world(&self) -> &World {
        &self.world_manager.world
    }
    pub fn nations(&self) -> &Vec<Nation> {
        self.world_manager.world.nations()
    }
    pub fn selected_hex(&self) -> Option<Hex> {
        self.selected_hex
    }

    pub fn read_message(&self) -> Option<String> {

        let message : Option<String>= match self.game_state {
            GameState::Default => {
                None
            }
            GameState::InitGame => {
                Some("Comienzo del juego".to_string())

            }
        };

        message

    }
}
