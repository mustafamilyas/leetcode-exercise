function resultingString(s: string): string {
    const stack = [];
    for(let i = 0; i < s.length; i++) {
        const curCharCode = s.charCodeAt(i);
        const prevCharCode = stack?.[stack.length - 1]?.charCodeAt(0) ?? Number.MAX_SAFE_INTEGER;
        const absDiff = Math.abs(curCharCode - prevCharCode); 
        if(absDiff == 1 || absDiff == 25) {
            stack.pop();
        } else {
            stack.push(s[i]);
        }
    }
    return stack.join('');
};