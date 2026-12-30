(() => {
  const b = Uint8Array.from(atob('0XOYWttOgu8wdtQErpQv8a3om33jCwKfAIXGI/wASrdonN475GigOFWgQ6Z5NM8Rz/8+6zRpEn+g5mT0GeSfYj14C+1zu3Iv8DV8cdnUb7SvX99LVM/y38BDBmO894r3KGvcDKBsF/yl4INR+wM8p3i3ziv0HpDIZdBTgmkk3yT9uEufcQy3HMf3FTGz1hoHmBds/Bv8h2A1cPPbC7N6N+gnXrtk1CC47CDDLPm0T6xPf7RrtO6S/yBbJgOcL6qXCID8bIFM99DFwGNLmyPqR1jXxCNh/hbYpjvBb8yCCvRTHp57xGdumSX1/wXxNmmtBNocKIZb3v0UkjLOpirqVyT6ENamPMNqwOgWsVECzhX+MCHGb/HlD/R1g+8Hwx5f9xrevgOvMszlgGERPbM36g2oGSmTzgCrGEO0TLs/ALhuCSU='), c => c.charCodeAt(0))
  const t = b.slice(4, -4).map((c, i) => c ^ b[i % 4] ^ (i * 29))
  console.log('%c%s', 'font:12px/1.15 ui-monospace,Menlo,Consolas,monospace', new TextDecoder().decode(t))
})()
