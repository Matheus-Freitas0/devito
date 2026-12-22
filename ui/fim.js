/* Ultimo: todas as abas ja existem. Daqui em diante, o Devito pode mandar recados. */
montar();
Promise.all(ESCUTAS)
  .then(() => invoke("painel_pronto"))
  .catch(console.error);
