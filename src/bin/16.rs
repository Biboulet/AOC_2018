use std::{
    collections::HashSet,
    slice::Iter,
    usize,
};

advent_of_code::solution!(16);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Opcode {
    Addr,
    Addi,
    Mulr,
    Muli,
    Banr,
    Bani,
    Borr,
    Bori,
    Setr,
    Seti,
    Gtir,
    Gtri,
    Gtrr,
    Eqir,
    Eqri,
    Eqrr,
}
impl Opcode {
    pub fn iterator() -> Iter<'static, Opcode> {
        static OPCODES: [Opcode; 16] = [
            Opcode::Addr,
            Opcode::Addi,
            Opcode::Mulr,
            Opcode::Muli,
            Opcode::Banr,
            Opcode::Bani,
            Opcode::Borr,
            Opcode::Bori,
            Opcode::Setr,
            Opcode::Seti,
            Opcode::Gtir,
            Opcode::Gtri,
            Opcode::Gtrr,
            Opcode::Eqir,
            Opcode::Eqri,
            Opcode::Eqrr,
        ];
        OPCODES.iter()
    }
}
#[derive(Clone, Copy, Debug)]
struct Instruction {
    opcode_num: usize,
    input_a: usize,
    input_b: usize,
    output: usize,
}
impl Instruction {
    pub fn new(input: [usize; 4]) -> Self {
        Instruction {
            opcode_num: input[0],
            input_a: input[1],
            input_b: input[2],
            output: input[3],
        }
    }

    pub fn run_instruction(&self, input_array: &[usize; 4], opcode: &Opcode) -> [usize; 4] {
        let mut new_array = *input_array;
        match opcode {
            Opcode::Addr => {
                new_array[self.output] = new_array[self.input_a] + new_array[self.input_b];
            }
            Opcode::Addi => {
                new_array[self.output] = new_array[self.input_a] + self.input_b;
            }
            Opcode::Mulr => {
                new_array[self.output] = new_array[self.input_a] * new_array[self.input_b];
            }
            Opcode::Muli => {
                new_array[self.output] = new_array[self.input_a] * self.input_b;
            }
            Opcode::Banr => {
                new_array[self.output] = new_array[self.input_a] & new_array[self.input_b];
            }
            Opcode::Bani => {
                new_array[self.output] = new_array[self.input_a] & self.input_b;
            }
            Opcode::Borr => {
                new_array[self.output] = new_array[self.input_a] | new_array[self.input_b];
            }
            Opcode::Bori => {
                new_array[self.output] = new_array[self.input_a] | self.input_b;
            }
            Opcode::Setr => {
                new_array[self.output] = new_array[self.input_a];
            }
            Opcode::Seti => {
                new_array[self.output] = self.input_a;
            }
            Opcode::Gtir => {
                new_array[self.output] = (self.input_a > new_array[self.input_b]) as usize;
            }
            Opcode::Gtri => {
                new_array[self.output] = (new_array[self.input_a] > self.input_b) as usize;
            }
            Opcode::Gtrr => {
                new_array[self.output] =
                    (new_array[self.input_a] > new_array[self.input_b]) as usize;
            }
            Opcode::Eqir => {
                new_array[self.output] = (self.input_a == new_array[self.input_b]) as usize;
            }
            Opcode::Eqri => {
                new_array[self.output] = (new_array[self.input_a] == self.input_b) as usize;
            }
            Opcode::Eqrr => {
                new_array[self.output] =
                    (new_array[self.input_a] == new_array[self.input_b]) as usize;
            }
        }
        new_array
    }
}
pub fn part_one(input: &str) -> Option<u32> {
    let (samples, _) = parse_input(input);
    Some(
        samples
            .iter()
            .map(|curr_sample| (get_all_valid_opcode(curr_sample).len() >= 3) as u32)
            .sum(),
    )
}
pub fn part_two(input: &str) -> Option<usize> {
    let (samples, instructions) = parse_input(input);
    let conversion_table: Vec<Opcode> = compute_conversion_table(samples);
    Some(compute_instructions(instructions, conversion_table)[0])
    
}

fn compute_instructions(
    instructions: Vec<[usize; 4]>,
    conversion_table: Vec<Opcode>,
) -> [usize; 4] {
    return instructions
        .iter()
        .fold([0; 4], |curr_registers: [usize; 4], curr_instr| {
            Instruction::new(*curr_instr)
                .run_instruction(&curr_registers, &conversion_table[curr_instr[0]])
        });
}

fn compute_conversion_table(samples: Vec<([usize; 4], Instruction, [usize; 4])>) -> Vec<Opcode> {
    let mut all_valid_matches_for_opcode: Vec<HashSet<Opcode>> = (0..16)
        .map(|_curr_opcode: usize| Opcode::iterator().copied().collect::<HashSet<Opcode>>())
        .collect();

    //1er guess depuis les samples
    for curr_sample in samples {
        let matching_opcode: HashSet<Opcode> = get_all_valid_opcode(&curr_sample)
            .iter().copied()
            .collect();
        all_valid_matches_for_opcode[curr_sample.1.opcode_num] = all_valid_matches_for_opcode
            [curr_sample.1.opcode_num]
            .intersection(&matching_opcode).copied()
            .collect();
    }
    //2ème en éliminant les opcodes déjà trouvés
    let mut opcode_found: HashSet<Opcode> = all_valid_matches_for_opcode
        .iter()
        .filter(|set| set.len() == 1)
        .map(|set| *set.iter().next().unwrap())
        .collect();

    while opcode_found.len() < 16 {
        all_valid_matches_for_opcode = all_valid_matches_for_opcode
            .iter()
            .map(|set| {
                if set.len() != 1 {
                    return set.difference(&opcode_found).copied().collect();
                }
                set.clone()
            })
            .collect::<Vec<HashSet<Opcode>>>();

        opcode_found = all_valid_matches_for_opcode
            .iter()
            .filter(|set| set.len() == 1)
            .map(|set| *set.iter().next().unwrap())
            .collect();
    }

    return all_valid_matches_for_opcode
        .iter()
        .map(|set| *set.iter().next().unwrap())
        .collect();
}

fn get_all_valid_opcode(curr_sample: &([usize; 4], Instruction, [usize; 4])) -> Vec<Opcode> {
    let (input, inst, output) = curr_sample;
    Opcode::iterator().fold(Vec::<Opcode>::new(), |mut valid_opcode, curr_opcode| {
        if inst.run_instruction(input, curr_opcode) == *output {
            valid_opcode.push(*curr_opcode);
        }
        valid_opcode
    })
}

fn parse_input(input: &str) -> (Vec<([usize; 4], Instruction, [usize; 4])>, Vec<[usize; 4]>) {
    let mut parts = input.split("\r\n\r\n\r\n\r\n");
    let samples = parts
        .next()
        .unwrap()
        .split("\r\n\r\n")
        .map(parse_sample)
        .collect();

    let test_part = parts
        .next()
        .unwrap()
        .split("\r\n")
        .map(parse_line)
        .collect();

    (samples, test_part)
}
fn parse_sample(input: &str) -> ([usize; 4], Instruction, [usize; 4]) {
    let mut args = input.split("\r\n");
    (
        parse_line(args.next().unwrap()),
        Instruction::new(parse_line(args.next().unwrap())),
        parse_line(args.next().unwrap()),
    )
}

fn parse_line(line: &str) -> [usize; 4] {
    let args: Vec<usize> = line
        .trim_start_matches("Before: [")
        .trim_start_matches("After:  [")
        .trim_end_matches(']')
        .replace(',', "")
        .split(' ')
        .map(|ele| ele.parse().unwrap())
        .collect();

    [args[0], args[1], args[2], args[3]]
}
