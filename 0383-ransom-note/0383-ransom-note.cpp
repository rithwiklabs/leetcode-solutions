class Solution {
public:
    bool canConstruct(string ran, string mag) {
        if(ran.length()>mag.length()) return false;
        int arr[26]={0};
        for(char ch : mag)
            arr[ch-'a']++;
        for(char ch : ran)
        {
            if(arr[ch-'a']==0)  return false;
            arr[ch-'a']--;
        }
        return true; 
    }
};