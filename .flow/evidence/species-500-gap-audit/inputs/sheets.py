import subprocess as sp
from pathlib import Path
ids='1 2 3 4a 5 6b 7a 8a 9b 10 11i 12a 13a 14a 15a 16o 17a 18a 19d 20pt 21i 22c 23a 24 25a 26a 27c 28e 29c 30a'.split()
def sheet(name,sources,width,n):
 a=['magick']
 for src in sources:
  if '-' not in src:src+='-0'
  assert Path(src+'.png').is_file()
  a+=['(',src+'.png','-resize',str(width),'-gravity','NorthWest','-font','/usr/share/fonts/liberation/LiberationSans-Regular.ttf','-pointsize',str(width//19),'-fill','white','-undercolor','#162434','-annotate','+5+5',' '+src+' ',')']
  if len(a)>5000:raise Exception()
 b=['magick']
 for i in range(0,len(sources),n):
  size=(len(a)-1)//len(sources)
  b+=['(']+a[1+i*size:1+(i+n)*size]+['+append',')']
 sp.run(b+['-append','-quality','88','../'+name+'.jpg'],check=True)
if __name__=='__main__':
 sheet('atlas',ids,344,5)
 sheet('pairs','11i-1 11i-2 11j-1 22c 22c-1 22d 28e 28e-1 28f 29c 29c-1 29d 30a 30a-1 30b'.split(),384,3)
 sheet('limits','2-1 3-1 8a-1 13a-1 4-2 4a-2 5-2 12-2 6b-1 6c-1 15a-1 18a-1 7a-1 26a-1 9a-1 9b-1 20pt-1 20pu-1 21h 21i-1 23-1 24-1 25a-1 27c-1'.split(),352,4)
 sheet('preview','30a 30a-1 29c 29c-1 4a 4a-2 2 2-1'.split(),316,2)
