/* memory and peripheral start addresses */
#define FLASH_BASE      0x08000000
#define SRAM_BASE       0x20000000
#define PERIPH_BASE     0x40000000
 
/* work out end of RAM address as initial stack pointer */
#define SRAM_SIZE       20*1024     // STM32F103RB has 20 Kbye of RAM
#define SRAM_END        (SRAM_BASE + SRAM_SIZE)
 
/* LED connected to PIN 14 of GPIOC */
#define LED_PIN         14

#define MODE_OUT_2	0x02	/* Output, 2 Mhz */

#define CONF_GP_UD	0x0	/* Pull up/down */
#define CONF_GP_PP	0x2	/* Push/Pull */
#define CONF_GP_OD	0x4	/* Open drain */
 
struct rcc {
	volatile unsigned long rc;	/* 0 - clock control */
	volatile unsigned long cfg;	/* 4 - clock config */
	volatile unsigned long cir;	/* 8 - clock interrupt */
	volatile unsigned long apb2;	/* c - peripheral reset */
	volatile unsigned long apb1;	/* 10 - peripheral reset */
	volatile unsigned long ape3;	/* 14 - peripheral enable */
	volatile unsigned long ape2;	/* 18 - peripheral enable */
	volatile unsigned long ape1;	/* 1c - peripheral enable */
	volatile unsigned long bdcr;	/* 20 - xx */
	volatile unsigned long csr;	/* 24 - xx */
};

#define GPIOA_ENABLE	0x04
#define GPIOB_ENABLE	0x08
#define GPIOC_ENABLE	0x10

#define RCC_BASE	(struct rcc *) 0x40021000

/* One of the 3 gpios */
struct gpio {
	volatile unsigned long cr[2];
	volatile unsigned long idr;
	volatile unsigned long odr;
	volatile unsigned long bsrr;
	volatile unsigned long brr;
	volatile unsigned long lock;
};

#define GPIOA_BASE	(struct gpio *) 0x40010800
#define GPIOB_BASE	(struct gpio *) 0x40010C00
#define GPIOC_BASE	(struct gpio *) 0x40011000 
 
/* user functions */
int main(void);
void delay(unsigned long count);
 
/* vector table */
unsigned long *vector_table[] __attribute__((section(".vector_table"))) =
{
    (unsigned long *)SRAM_END,   // initial stack pointer 
    (unsigned long *)main        // main as Reset_Handler
};
 
int main()
{
    int conf;
	int shift;
    struct gpio *gpioc = GPIOC_BASE;
    struct rcc *rp = RCC_BASE;

	/* Turn on GPIO C */
	rp->ape2 |= GPIOC_ENABLE;
     
    /* set LED pin output mode */
    shift = (LED_PIN - 8) * 4;
	conf = gpioc->cr[1] & ~(0xf<<shift);
	conf |= (MODE_OUT_2| CONF_GP_PP) << shift;
	gpioc->cr[1] = conf;

    while(1)
    {
        gpioc->bsrr = 1<<LED_PIN;  // set LED pin high
        delay(200000);
        gpioc->brr = 1<<LED_PIN;  // set LED pin low
        delay(200000);
    }
}
 
void delay(unsigned long count)
{
    while(count--);
}
