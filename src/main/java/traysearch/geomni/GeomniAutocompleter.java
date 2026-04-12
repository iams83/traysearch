package traysearch.geomni;

import java.io.File;
import java.io.IOException;
import java.net.URI;
import java.net.URISyntaxException;

import javax.imageio.ImageIO;
import javax.swing.ImageIcon;
import javax.swing.JFrame;
import javax.swing.JMenuItem;

import traysearch.Autocompleter;
import traysearch.AutocompleterInterface;
import traysearch.Suggestion;
import traysearch.file.FileSuggestion;
import traysearch.web.WebSuggestion;

public class GeomniAutocompleter implements AutocompleterInterface
{
    static ImageIcon icon;
    
    static
    {
        ImageIcon icon0 = null;
        
        try
        {
            icon0 = new ImageIcon(ImageIO.read(GeomniAutocompleter.class.getResourceAsStream("geomni.ico"))); //$NON-NLS-1$
        }
        catch (IOException e)
        {
            e.printStackTrace(System.err);
            
            System.exit(-1);
        }
        finally
        {
            icon = icon0;
        }
    }
    
    
    @Override
    public String getPrefix()
    {
        return "";
    }

    @Override
    public void autocomplete(Autocompleter autocompleter, String text, JFrame parent)
    {
        text = text.trim();
        
        WebSuggestion suggestion = (WebSuggestion) this.validate(text, parent);
        
        if (suggestion != null)
            autocompleter.publishSuggestions(suggestion);
    }

    @Override
    public Suggestion validate(String text, JFrame parent)
    {
        text = text.trim();
        
        try
        {
            if (text.matches("GeoCloud [0-9]+(\\.[0-9]+)+"))
            {
                text = text.substring("GeoCloud ".length());
            }
            
            if (text.matches("[0-9]+(\\.[0-9]+)+"))
            {
                return new FileSuggestion("GeoCloud " + text, 
                            new File("Z:\\software\\SketchProduction\\Win32\\" + text + "\\GeoCloud-" + text + ".exe"),
                            true);
            }
            
            if (text.startsWith("open "))
            {
                int propertyID = Integer.parseInt(text.substring("open".length()).trim());
                
                try
                {
                    URI url = new URI("pixw://?property=" + propertyID);
                 
                    return new WebSuggestion(text, url.toString(), url, GeomniAutocompleter.icon);
                }
                catch (URISyntaxException e)
                {
                    // Do nothing
                }
            }

            else if (text.startsWith("betamsp "))
            {
                int propertyID = Integer.parseInt(text.substring("betamsp".length()).trim());
                
                try
                {
                    URI url = new URI("https://beta.xactwareinsight.com/MSPWorkManager/tasks/GetTaskPropertyById?property_id=" + propertyID);
                 
                    return new WebSuggestion(text, url.toString(), url, GeomniAutocompleter.icon);
                }
                catch (URISyntaxException e)
                {
                    // Do nothing
                }
            }
            
            else if (text.startsWith("msp "))
            {
                int propertyID = Integer.parseInt(text.substring("msp".length()).trim());
                
                try
                {
                    URI url = new URI("https://www.xactwareinsight.com/MSPWorkManager/tasks/GetTaskPropertyById?property_id=" + propertyID);
                 
                    return new WebSuggestion(text, url.toString(), url, GeomniAutocompleter.icon);
                }
                catch (URISyntaxException e)
                {
                    // Do nothing
                }
            }
            
            else if (text.startsWith("portal "))
            {
                int propertyID = Integer.parseInt(text.substring("portal".length()).trim());
                
                try
                {
                    URI url = new URI("https://www.xactwareinsight.com/portal/Project/?id=" + propertyID);
                 
                    return new WebSuggestion(text, url.toString(), url, GeomniAutocompleter.icon);
                }
                catch (URISyntaxException e)
                {
                    // Do nothing
                }
            }
            
            else if (text.startsWith("betaportal "))
            {
                int propertyID = Integer.parseInt(text.substring("betaportal".length()).trim());
                
                try
                {
                    URI url = new URI("https://beta.xactwareinsight.com/portal/Project/?id=" + propertyID);
                 
                    return new WebSuggestion(text, url.toString(), url, GeomniAutocompleter.icon);
                }
                catch (URISyntaxException e)
                {
                    // Do nothing
                }
            }
        }
        catch(NumberFormatException e)
        {
            // Do nothing
        }

        return null;
    }

    @Override
    public JMenuItem getSystemTrayMenuItem()
    {
        return null;
    }
}
