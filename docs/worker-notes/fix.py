import sys
for f in sys.argv[1:]:
    L=open(f).read().split('\n'); out=[]; i=0; ch=False
    while i<len(L):
        if L[i].strip().startswith('#[expect(') and not L[i].strip().endswith(']'):
            j=i
            while not L[j].strip().endswith(')]'): j+=1
            if L[j+1].strip().startswith(('pub fn','pub const fn')):
                blk=L[i:j+1]
                k=len(out)
                while k>0 and out[k-1].strip().startswith('///'): k-=1
                out[k:k]=blk; i=j+1; ch=True; continue
        out.append(L[i]); i+=1
    if ch: open(f,'w').write('\n'.join(out)); print('fixed',f)
