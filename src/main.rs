use std::{collections::{HashMap, btree_map::{Keys, Values}}, hash::Hash};

//GETTING THE SINGLE ONE
fn main(){
    let mut contest = HashMap::new();

    contest.insert(String::from("David"), 99);
    contest.insert(String::from("Sonia"), 65);
    contest.insert(String::from("Vicky"), 23);

    let team1_leader = String::from("David");
    let winner = contest.get(&team1_leader).copied().unwrap_or(0);

    println!("{}", winner)

}

//MEDIAN OF NUMBERS

// fn main(){
//     let mut  median = vec![1,4,5,10,8,19,23,6,9,10]; //get the list of numbers first of all

//     median.sort(); //sort it all from the smallest to the highest

//     let mid = median.len() / 2; //the lenght of it divided by 2

//     println!("The median is : {}", mid) //the output
// }