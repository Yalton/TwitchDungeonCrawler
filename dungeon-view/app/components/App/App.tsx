import './App.css'
import '../../styles/index.css'
// import React, { Component } from 'react';

import React, { ReactNode } from 'react';

interface AppProps {
  children: ReactNode;
}

const App: React.FC<AppProps> = ({ children }) => (
  <>
    <main>
      {children}
    </main>
  </>
);

export default App;