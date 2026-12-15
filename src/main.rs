use std::{io};
fn main() {
    const SIGNE: [char; 4] = ['+', '-', '*', '/'];

    
   
    


    // Créer une chaine de caracthére vide
    let mut operation = String::new();
    let mut choix = String::new();
    loop {
        let mut num1 = "";
        let mut num2 = "";
        let mut signe = ' ';
        println!("Quel est votre opération ?");
        
        

        // C'est comme un input en python
        operation.clear();
        io::stdin()
            .read_line(&mut operation)
            .expect("Erreur de lecture");
        let operation_clean = operation.trim();

        // Supprime les espace quand on retourne a la ligne 
        for (index,element) in operation_clean.char_indices()  {
            if SIGNE.contains(&element) {
                num1 = &operation_clean[..index];
                num2 = &operation_clean[index+1..];
                signe = element;



            }
        }
        // Transforme en int
        let num1: f64 = num1.parse().unwrap();
        let num2: f64 = num2.parse().unwrap();
        // Calcule le resultat
        let resultat = match signe {
            '+' => num1 + num2,
            '-' => num1 - num2,
            '*' => num1 * num2,
            '/' => num1 / num2,
            _ => 0.0,
        };
        println!("le resultat c'est  {:.2}",resultat);
        println!("Est ce que vous voulez continuer a calculer ? Oui(o) Non(n)");
        io::stdin()
            .read_line(&mut choix)
            .expect("Erreur de lecture");
        if choix.trim() == ("n") {
            break;
        }
        else if choix.trim() == ("o") {
            choix.clear();
            
        }
        else {
            break;
        }
    }



}
