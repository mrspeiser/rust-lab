
pub fn make_numbers() -> Vec<i32> {
    vec![1,2,3]
}

pub fn append_number(v: &mut Vec<i32>,num: i32 ){
    v.push(num);
}

pub fn pop_number(v: &mut Vec<i32>){
    v.pop();
}

pub fn get_number(v: &[i32], index: usize) -> Option<i32> {
    v.get(index).copied()
}

pub fn insert_front(v: &mut Vec<i32>, num: i32) {
    v.insert(0, num);
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    pub fn test_make_numbers(){
        assert_eq!(make_numbers(), [1,2,3])
    }

    #[test]
    pub fn test_append_num(){
        let mut nums = make_numbers();
        append_number(&mut nums, 5);
        assert_eq!(nums, [1,2,3,5]);
    }

    #[test]
    pub fn test_vec_pop(){
        let mut nums = make_numbers();
        pop_number(&mut nums);
        assert_eq!(nums, [1,2]);
    }

    #[test]
    pub fn test_get_number(){
        let nums = make_numbers();
        let found = get_number(&nums, 1);
        assert_eq!(found, Some(2));
        let not_found = get_number(&nums, 3);
        assert_eq!(not_found, None);
    }

    #[test]
    pub fn test_insert_front(){
        let mut nums = make_numbers();
        insert_front(&mut nums, 5);
        assert_eq!(nums, [5,1,2,3]);
    }
}
