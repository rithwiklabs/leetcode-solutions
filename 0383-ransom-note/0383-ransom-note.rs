impl Solution {
    pub fn can_construct(ran: String, mag: String) -> bool {
        if ran.len()>mag.len()
        {
            return false;
        }
        let mut arr = vec![0; 26];
        for ch in mag.chars()
        {
            arr[(ch as u8 - b'a') as usize]+=1;
        }
        for ch in ran.chars()
        {
            if arr[(ch as u8 - b'a') as usize] == 0
            {
                return false;
            }  
            arr[(ch as u8 - b'a') as usize]-=1;
        }
        return true;
    }
}