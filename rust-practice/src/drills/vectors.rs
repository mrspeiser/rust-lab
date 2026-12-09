
pub fn make_numbers() -> Vec<i32> {
    vec![1,2,3]
}

pub fn append_number(v: &mut Vec<i32>,num: i32 ){
    v.push(num);
}

pub fn pop_number(v: &mut Vec<i32>){
    v.pop();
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
}
