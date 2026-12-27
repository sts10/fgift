pub mod reader;
use rand::prelude::*;
use rand::rng;
use std::fs::File;
use std::io;
use std::io::BufRead;
use std::io::BufReader;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Person {
    pub name: String,
    pub family_number: Option<usize>,
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct Assignment {
    pub giver: Person,
    pub receiver: Person,
}

/// A failed draw (`Ok(None)`) can be retried. Invalid special requests cannot.
pub fn find_gift_givers(
    persons: &[Person],               // this is like &Vec<Person>
    previous_years_giving: &[String], // and this is like &Vec<String>, but it's a slice
    special_requests: &Option<Vec<String>>,
) -> Result<Option<Vec<Assignment>>, String> {
    // First, handle special requests
    let assignment_pairs_after_special_requests: Vec<Assignment> = match special_requests {
        Some(requests) => parse_special_requests(persons, requests)?,
        None => Vec::new(),
    };
    Ok(finish_assignments_consider_previous_years(
        persons,
        assignment_pairs_after_special_requests,
        previous_years_giving,
    ))
}

fn finish_assignments_consider_previous_years(
    persons: &[Person],
    existing_assignment_pairs: Vec<Assignment>,
    previous_years_giving: &[String],
) -> Option<Vec<Assignment>> {
    let mut assignment_pairs = existing_assignment_pairs;
    // Now do the rest of the random assignments, with consideration for avoiding previous years'
    // assignments
    for giver in persons {
        // Skip givers who were assigned in special requests -- we've already added them to
        // assignment_pairs in parse_special_requests
        if assignment_pairs.iter().any(|pair| &pair.giver == giver) {
            continue;
        }

        // If we're here, we didn't find a special request of who they should give to,
        // so we need to find a receiver for them
        match find_receiver_for(giver, persons, &assignment_pairs, previous_years_giving) {
            Some(receiver) => {
                assignment_pairs.push(Assignment {
                    giver: giver.clone(),
                    receiver,
                });
            }
            None => {
                return None;
            }
        }
    }
    Some(assignment_pairs)
}

fn parse_special_requests(
    persons: &[Person],
    special_requests: &[String],
) -> Result<Vec<Assignment>, String> {
    let mut assignments: Vec<Assignment> = Vec::new();
    for (index, request) in special_requests.iter().enumerate() {
        let line = index + 1;
        let (giver, receiver) = request.split_once(" gives to ").ok_or_else(|| {
            format!("Special request on line {line}: expected 'giver gives to receiver'")
        })?;
        let lookup = |name: &str| {
            persons
                .iter()
                .find(|p| p.name == name)
                .cloned()
                .ok_or_else(|| {
                    format!("Special request on line {line}: {name:?} not found in the names file")
                })
        };
        let giver = lookup(giver)?;
        let receiver = lookup(receiver)?;
        if assignments
            .iter()
            .any(|a| a.giver == giver || a.receiver == receiver)
        {
            return Err(format!(
                "Special request on line {line}: repeated giver or receiver"
            ));
        }
        assignments.push(Assignment { giver, receiver });
    }
    Ok(assignments)
}

fn find_receiver_for(
    giver: &Person,
    persons: &[Person],
    existing_assignment_pairs: &[Assignment],
    previous_years_giving: &[String],
) -> Option<Person> {
    let mut rng = rng();
    let mut potential_receiver: &Person;

    // We're arbitrarily going to try to find a good receiver 1000 times.
    // If we cannot find a good receiver in 1,000 tries, we very likely have
    // an impossible situation.
    for _n in 0..1000 {
        // We could use the ? syntax here, but I appreciate verboseness in this case
        potential_receiver = match persons.choose(&mut rng) {
            Some(person) => person,
            // Something is wrong, maybe persons is empty
            None => return None,
        };

        // What makes a GOOD receiver?
        //   - potential receiver is NOT already receiving
        //   - potential receiver is NOT this giver
        //   - potential receiver is NOT in this giver's family
        //   - potential receiver has NOT given to this person in previous years

        if !existing_assignment_pairs
            .iter()
            .any(|pair| &pair.receiver == potential_receiver)
            && potential_receiver != giver
            && giver.family_number != potential_receiver.family_number
            && !previous_years_giving.contains(&format!(
                "{} gives to {}",
                giver.name, potential_receiver.name
            ))
        {
            return Some(potential_receiver.clone());
        } else {
            // return to top of loop and randomly choose another potential_receiver
            continue;
        }
    }
    // Failed to find a receiver for this giver even after 1,000 attempts.
    // Think this means we painted ourselves in a corner given the given
    // restrictions. So we need to start over.
    // Return None and handle this issue elsewhere.
    None
}

pub fn verify_assignments(persons: &[Person], assignment_pairs: &[Assignment]) -> bool {
    if assignment_pairs.len() != persons.len() {
        return false;
    }
    for name in persons {
        // Look through assignments to make sure this name is a giver (gives to someone)...
        let gives: bool = assignment_pairs.iter().any(|pair| &pair.giver == name);
        // and is a receiver (receives from someone)
        let receives: bool = assignment_pairs.iter().any(|pair| &pair.receiver == name);

        // If we at any point have a name that doesn't give or doesn't receive
        // we know this is a bad and unverified list of assignments
        if !gives || !receives {
            return false;
        }
    }
    true
}

pub fn make_persons(families: Vec<Vec<String>>) -> Vec<Person> {
    let mut persons: Vec<Person> = Vec::new();

    for (number, family) in families.iter().enumerate() {
        for name in family {
            persons.push(Person {
                name: name.to_string(),
                family_number: Some(number),
            });
        }
    }
    persons
}

pub fn shuffle_persons(mut v: Vec<Person>) -> Vec<Person> {
    let mut rng = rng();
    v.shuffle(&mut rng);
    v
}

pub fn sort_assignments_alphabetically(mut assignments: Vec<Assignment>) -> Vec<Assignment> {
    assignments
        .sort_by(|assignment1, assignment2| assignment1.giver.name.cmp(&assignment2.giver.name));
    assignments
}

pub fn read_by_line(file_path: &Path) -> io::Result<Vec<String>> {
    read_by_line_with_limit(file_path, None)
}

/// Read and trim lines from the top of the file, stopping at the given limit, if any.
pub fn read_by_line_with_limit(file_path: &Path, limit: Option<usize>) -> io::Result<Vec<String>> {
    BufReader::new(File::open(file_path)?)
        .lines()
        .take(limit.unwrap_or(usize::MAX))
        .map(|line| Ok(line?.trim().to_string()))
        .collect()
}
