impl Solution {
    pub fn lemonade_change(bills: Vec<i32>) -> bool {
        let (mut c5, mut c10)=(0,0);
        for i in 0..bills.len()
        {
            if bills[i]==5
            {
                c5+=1;
            }
            else if bills[i]==10
            {
                if c5==0
                {
                    return false; 
                }
                c5-=1;c10+=1;
            }
            else
            {
                if c5>0 && c10>0
                {
                    c5-=1;c10-=1;
                }
                else if c5>=3
                {
                    c5-=3;
                }
                else{
                    return  false;
                }
            }
        }
        true
    }
}