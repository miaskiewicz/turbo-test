test('unhandled bare rejection is a test failure',async()=>{Promise.reject(new Error('bare unhandled sentinel'));await new Promise(resolve=>setTimeout(resolve,25))});
