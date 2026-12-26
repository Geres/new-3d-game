// Небо, дим, туман і мазки пензля для заставок. gcc -O3 -march=native -ffast-math -shared -fPIC paint.c -o /tmp/paint.so -lm
#include <math.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
static float h2(int x,int y,int s){uint32_t n=(uint32_t)x*374761393u+(uint32_t)y*668265263u+(uint32_t)s*2246822519u;n=(n^(n>>13))*1274126177u;n^=n>>16;return (n&0xffffff)/16777215.0f;}
static float ns(float x,float y,int s){int i=(int)floorf(x),j=(int)floorf(y);float a=x-i,b=y-j;a=a*a*a*(a*(a*6-15)+10);b=b*b*b*(b*(b*6-15)+10);
 float p=h2(i,j,s),q=h2(i+1,j,s),r=h2(i,j+1,s),t=h2(i+1,j+1,s);return p+(q-p)*a+(r-p)*b+(p-q-r+t)*a*b;}
static float fbm(float x,float y,int s,int o){float v=0,a=.5f;for(int k=0;k<o;k++){v+=a*ns(x,y,s+k*17);float t=x*.8f*2.03f-y*.6f*2.03f;y=x*.6f*2.03f+y*.8f*2.03f;x=t;a*=.5f;}return v;}
static float cl(float x){return x<0?0:x>1?1:x;}
static float sm(float a,float b,float x){x=cl((x-a)/(b-a));return x*x*(3-2*x);}
static float cloud(float u,float v,int s,int o){float qx=fbm(u*1.1f,v*1.9f,s,4),qy=fbm(u*1.1f+5.2f,v*1.9f+1.3f,s+3,4);return fbm(u*1.5f+qx*2.6f,v*2.7f+qy*2.0f,s+9,o);}
// небо: pal = ядро, тепле, середнє, темне, світло хмар, тінь хмар (RGB 0..1)
void sky(float*o,int W,int H,float sx,float sy,const float*pal,int seed,float cover){
 #pragma omp parallel for schedule(dynamic,8)
 for(int y=0;y<H;y++)for(int x=0;x<W;x++){
  float u=(x-W*.5f)/H,v=(float)y/H; float dx=u-sx,dy=(v-sy)*1.25f,d=sqrtf(dx*dx+dy*dy);
  float a=expf(-d*7.5f),b=expf(-d*2.6f),c=expf(-d*1.05f); float col[3];
  for(int k=0;k<3;k++)col[k]=pal[9+k]*(1-c)+pal[6+k]*c*(1-b)+pal[3+k]*b*(1-a)+pal[k]*a*1.25f;
  float n=cloud(u,v,seed,7),lx=u+(sx-u)*.09f,ly=v+(sy-v)*.09f,n2=cloud(lx,ly,seed,5);
  float den=sm(cover,cover+.17f,n);
  float lit=cl(.5f+(n-n2)*6.5f)*expf(-d*1.5f)*1.3f+expf(-d*5.5f)*.4f;
  float edge=sm(cover+.02f,cover+.1f,n)*(1-sm(cover+.1f,cover+.24f,n))*expf(-d*1.5f);
  float*p=o+(y*(size_t)W+x)*3; for(int k=0;k<3;k++){float cc=pal[15+k]*(1-lit)+pal[12+k]*lit+pal[3+k]*edge*.8f;p[k]=col[k]*(1-den*.9f)+cc*den*.9f;}
 }}
// клубчастий дим: маска 0..1
void smoke(float*o,int W,int H,float sc,float ox,float oy,int seed,float lo,float hi){
 #pragma omp parallel for schedule(dynamic,8)
 for(int y=0;y<H;y++)for(int x=0;x<W;x++){float u=(x-W*.5f)/H*sc+ox,v=(float)y/H*sc+oy;o[y*(size_t)W+x]=sm(lo,hi,cloud(u,v,seed,7));}}
// узагальнений фільтр Кувахари вздовж напряму мазка
void brush(const uint8_t*s,uint8_t*d,int W,int H,const float*ang,const float*coh,int R){
 #pragma omp parallel for schedule(dynamic,4)
 for(int y=0;y<H;y++)for(int x=0;x<W;x++){
  size_t i=y*(size_t)W+x; float a=ang[i],e=1+coh[i]*1.3f,ca=cosf(a),sa=sinf(a);
  float m[8][3]={{0}},q[8]={0},w[8]={0};
  for(int j=-R;j<=R;j++)for(int k=-R;k<=R;k++){float r2=(j*j+k*k)/(float)(R*R);if(r2>1)continue;
   float lx=k*e*.8f,ly=j/e; int X=x+(int)lrintf(lx*ca-ly*sa),Y=y+(int)lrintf(lx*sa+ly*ca);
   if(X<0)X=0;if(Y<0)Y=0;if(X>=W)X=W-1;if(Y>=H)Y=H-1; const uint8_t*p=s+(Y*(size_t)W+X)*3;
   float g=expf(-r2*2); int n; if(!j&&!k){for(n=0;n<8;n++){w[n]+=1;for(int c=0;c<3;c++)m[n][c]+=p[c];q[n]+=p[0]*p[0]+p[1]*p[1]+p[2]*p[2];}continue;}
   n=((int)((atan2f(j,k)+M_PI)*(4/M_PI)))&7; w[n]+=g;for(int c=0;c<3;c++)m[n][c]+=g*p[c];q[n]+=g*(p[0]*p[0]+p[1]*p[1]+p[2]*p[2]);}
  float T=0,C[3]={0};for(int n=0;n<8;n++){float v=q[n]/w[n];for(int c=0;c<3;c++){m[n][c]/=w[n];v-=m[n][c]*m[n][c];}
   float z=1/(1+powf((v<0?0:v)/60.f,3.5f)); z+=1e-9f;T+=z;for(int c=0;c<3;c++)C[c]+=z*m[n][c];}
  for(int c=0;c<3;c++)d[i*3+c]=(uint8_t)(C[c]/T+.5f);
 }}
