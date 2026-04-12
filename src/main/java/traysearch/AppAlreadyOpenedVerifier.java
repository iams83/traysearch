package traysearch;

import java.awt.TrayIcon;
import java.awt.TrayIcon.MessageType;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.net.InetSocketAddress;
import java.net.MalformedURLException;
import java.net.URI;
import java.net.URISyntaxException;

import com.sun.net.httpserver.HttpContext;
import com.sun.net.httpserver.HttpExchange;
import com.sun.net.httpserver.HttpHandler;
import com.sun.net.httpserver.HttpServer;

public class AppAlreadyOpenedVerifier
{
    final private int port;
    final private String message;
    
    private TrayIcon trayIcon = null;
    
    public AppAlreadyOpenedVerifier(int port, String message)
    {
        this.port = port;
        this.message = message;
    }
    
    public boolean verify()
    {
        try
        {
        	HttpServer server = HttpServer.create(new InetSocketAddress("localhost", this.port), 0);
        	
        	HttpContext context = server.createContext("/");
            context.setHandler(new HttpHandler()
            {
				@Override
				public void handle(HttpExchange exchange) throws IOException
				{
					if (AppAlreadyOpenedVerifier.this.trayIcon != null)
						AppAlreadyOpenedVerifier.this.trayIcon.displayMessage(null, 
								AppAlreadyOpenedVerifier.this.message, MessageType.INFO);
			        
					String response = "Hi there!";
			        
					exchange.sendResponseHeaders(200, response.getBytes().length);
			        
			        try (OutputStream os = exchange.getResponseBody())
			        {
			        	os.write(response.getBytes());
			        }
				}
			});
            server.start();
            
            return true;
        }
        catch(Throwable e)
        {
            try (InputStream conn = new URI("http://localhost:" + this.port + "/").toURL().openStream())
            {
                // Do nothing
            }
            catch (MalformedURLException e1)
            {
                e.printStackTrace(System.err);
                
                System.exit(-1);
            }
            catch (IOException e1)
            {
                e.printStackTrace(System.err);
                
                System.exit(-1);
            }
            catch (URISyntaxException e2)
            {
                e2.printStackTrace();
                
                System.exit(-1);
            }
            
            return false;
        }
    }
    
    public void setTrayIcon(TrayIcon trayIcon)
    {
        this.trayIcon = trayIcon;
    }
}
