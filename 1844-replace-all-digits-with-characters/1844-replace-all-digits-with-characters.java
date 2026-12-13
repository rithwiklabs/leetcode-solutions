class Solution {
    static char shift(char ch , int idx)
    {
        return (char)('a'+(ch-'a'+idx)%26);
    }
    public String replaceDigits(String s) {
        StringBuilder str = new StringBuilder();
        char[] c = s.toCharArray();
        for(int i=0;i<s.length();i+=2)
        {
            str.append(c[i]);
            if(i+1<s.length())
                str.append(shift(c[i],c[i+1]-'0'));
        }
        return str.toString();
    }
}