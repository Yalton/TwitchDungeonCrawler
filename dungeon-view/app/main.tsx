// import {React} from 'react';
import ReactDOM from 'react-dom/client';
// import { render } from 'react-dom';

import {
  BrowserRouter as Router,
  Route,
  Routes
} from 'react-router-dom'

import App from './components/App/App';
import Home from './components/Home/Home';
import Lobby from './components/Lobby/Lobby';
import Game from './components/Game/Game';

const root = document.getElementById('root')!;

ReactDOM.createRoot(root).render((
    <Router>
      <App>
        <Routes>
          <Route path="/" element={<Home/>}/>
          <Route path="/lobby" element={<Lobby/>}/>
          <Route path="/game" element={<Game/>}/>
          {/* <Route exact path="/gentiles" component={GenerateTiles}/> */}
        </Routes>
      </App>
    </Router>
  ))


  
// const root = document.getElementById('root')!;
// ReactDOM.createRoot(root).render(
//     <>
//     <main>
//         {Children}
//     </main>
//     <React.StrictMode>
//         <App/>
//     </React.StrictMode>,
//     </>
// )
