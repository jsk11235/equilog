use std::fmt::Error;

pub fn is_permutation(input: &[usize]) -> bool {
    let mut used = vec![false; input.len()];
    for new in input {
        if *new >= input.len() || used[*new] {
            return false;
        }

        used[*new] = true;
    }

    return true;
}

pub fn reverse_permutation_checked(in_to_out: &[usize]) -> Result<Vec<usize>, Error> {
    if !is_permutation(in_to_out) {
        return Err(Error {});
    }
    let mut out_to_in = vec![0; in_to_out.len()];
    for (input, output) in in_to_out.iter().enumerate() {
        out_to_in[*output] = input;
    }
    Ok(out_to_in)
}

pub fn permute_checked<T: Clone>(original: &[T], dst_to_src: &[usize]) -> Result<Vec<T>, Error> {
    if original.len() != dst_to_src.len() || !is_permutation(dst_to_src) {
        return Err(Error {});
    }

    let result = dst_to_src
        .iter()
        .map(|idx| original[*idx].clone())
        .collect();

    Ok(result)
}

#[cfg(test)]
mod test {
    use crate::utils::is_permutation;

    #[test]
    fn check_permutation() {
        assert!(is_permutation(&[1, 4, 0, 3, 2]));
        assert!(!is_permutation(&[1, 4, 5, 3, 2]));
    }
}
