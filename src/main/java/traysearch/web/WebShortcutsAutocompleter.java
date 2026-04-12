package traysearch.web;

import java.awt.Desktop;
import java.awt.event.ActionEvent;
import java.awt.event.ActionListener;
import java.io.BufferedReader;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileNotFoundException;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStreamReader;
import java.io.OutputStreamWriter;
import java.net.URI;
import java.net.URISyntaxException;
import java.util.ArrayList;
import java.util.Collection;
import java.util.Comparator;

import javax.swing.JFrame;
import javax.swing.JMenuItem;

import traysearch.Autocompleter;
import traysearch.AutocompleterInterface;
import traysearch.Messages;
import traysearch.SearchDialog;
import traysearch.Suggestion;
import traysearch.file.FileAutocompleter;
import traysearch.rsrc.Resources;

public class WebShortcutsAutocompleter implements AutocompleterInterface
{
    public final static File DEFAULT_TRAY_SEARCH_CONFIGURATION_FILE = 
            FileAutocompleter.getFileFromText("%APPDATA%\\TraySearch\\TraySearchURLs.txt");

    public static File configurationFile = DEFAULT_TRAY_SEARCH_CONFIGURATION_FILE;

    private static long configFileLastModified = -1L;

    private static final ArrayList<WebShortcut> shortcuts = new ArrayList<WebShortcut>();
    
    static public void loadConfigFile()
    {
        if (!WebShortcutsAutocompleter.configurationFile.exists())
            return;

        long lastModified = WebShortcutsAutocompleter.configurationFile.lastModified();
        
        if (lastModified == WebShortcutsAutocompleter.configFileLastModified)
            return;
        
        WebShortcutsAutocompleter.configFileLastModified = lastModified;
        
        System.out.println("Loading TraySearch web shortcuts file...");
        
        try (BufferedReader configFile = new BufferedReader(new InputStreamReader(
                new FileInputStream(WebShortcutsAutocompleter.configurationFile), "UTF-8")))
        {
            WebShortcutsAutocompleter.shortcuts.clear();
            
            String line;
            
            while ((line = configFile.readLine()) != null)
            {
                line = line.trim().replaceAll("\\s*\t\\s*", "\t");
                
                if (!line.startsWith("#"))
                {
                    int indexOfColon = line.indexOf('\t');
                    
                    if (indexOfColon != -1)
                    {
                        try
                        {
                            URI url = new URI(line.substring(0, indexOfColon).trim());
        
                            String keyList = line.substring(indexOfColon + 1).trim();
                            
                            String displayValue = keyList.replaceAll("\\|.*", "");
                            
                            WebShortcut fileShortcut = new WebShortcut(displayValue, url.toString(), url);
                            
                            int index = WebShortcutsAutocompleter.shortcuts.indexOf(fileShortcut);
                            
                            if (index != -1)
                                fileShortcut = WebShortcutsAutocompleter.shortcuts.get(index);
                            else
                                WebShortcutsAutocompleter.shortcuts.add(fileShortcut);
                            
                            for (String key : keyList.split("\\|"))
                                fileShortcut.addAlias(key);
                        }
                        catch(URISyntaxException e)
                        {
                            e.printStackTrace(System.err);
                        }
                    }
                }
            }
        }
        catch(IOException e)
        {
            SearchDialog.showMessageDialog(null, e);
        }
    }

    static void saveConfigFile()
    {
        WebShortcutsAutocompleter.shortcuts.sort(new Comparator<WebShortcut>()
        {
            @Override
            public int compare(WebShortcut o1, WebShortcut o2)
            {
                return o1.url.toString().compareTo(o2.url.toString());
            }
        });
        
        System.out.println("Saving TraySearch web shortcuts file");
        
        if (!WebShortcutsAutocompleter.configurationFile.getParentFile().exists())
            WebShortcutsAutocompleter.configurationFile.getParentFile().mkdirs();
        
        try (OutputStreamWriter fw = new OutputStreamWriter(new FileOutputStream(WebShortcutsAutocompleter.configurationFile), "UTF-8"))
        {
            for (WebShortcut fileShortcut : WebShortcutsAutocompleter.shortcuts)
                fw.append(fileShortcut.url + "\t" + String.join("|", fileShortcut.listAlias()) + System.lineSeparator());
        }
        catch(IOException e)
        {
            SearchDialog.showMessageDialog(null, e);
        }
        
        WebShortcutsAutocompleter.configFileLastModified = WebShortcutsAutocompleter.configurationFile.lastModified();
    }
    
    static public Collection<WebShortcut> listShortcuts()
    {
        return WebShortcutsAutocompleter.shortcuts;
    }

    @Override
    public String getPrefix()
    {
        return null;
    }

    @Override
    public void autocomplete(Autocompleter autocompleter, String text, JFrame parent)
    {
        WebShortcutsAutocompleter.loadConfigFile();
        
        if (text.isEmpty())
            return;
        
        if (text.equals("*"))
        {
            if (WebShortcutsAutocompleter.shortcuts.isEmpty())
                autocompleter.publishSuggestions(new Suggestion.NoSuggestion(
                        Messages.getString("FileShortcutsAutocompleter.NoShortcutsSuggestion"), Resources.InfoIcon));
            
            for (WebShortcut fileShortcut : WebShortcutsAutocompleter.shortcuts)
            {
                autocompleter.publishSuggestions(fileShortcut);
                
                if (autocompleter.wasCancelled())
                    return;
            }
        }
        else
        {
            String simplifiedText = FileAutocompleter.simplifyKeyName(text);
            
            for (WebShortcut fileShortcut : WebShortcutsAutocompleter.shortcuts)
            {
                for (String alias : fileShortcut.listAlias())
                {
                    String simplifiedAlias = FileAutocompleter.simplifyKeyName(alias); 
                    
                    if (!simplifiedAlias.equals(simplifiedText) && simplifiedAlias.startsWith(simplifiedText))
                    {
                        autocompleter.publishSuggestions(fileShortcut);
                        break;
                    }

                    if (autocompleter.wasCancelled())
                        return;
                }                
            }
        }
    }
    

    @Override
    public Suggestion validate(String text, JFrame parent)
    {
        if (text.isEmpty())
            return null;
        
        text = text.replaceAll("[ \t\r\n\b\f]+$", "");
        
        String simplifiedText = FileAutocompleter.simplifyKeyName(text);
        
        for (WebShortcut fileShortcut : WebShortcutsAutocompleter.shortcuts)
        {
            for (String alias : fileShortcut.listAlias())
            {
                String simplifiedAlias = FileAutocompleter.simplifyKeyName(alias); 
                
                if (simplifiedAlias.equals(simplifiedText))
                    return fileShortcut; 
            }
        }
        
        return null;
    }

    public static void removeSuggestion(WebShortcut key)
    {
        WebShortcutsAutocompleter.shortcuts.remove(key);
        WebShortcutsAutocompleter.saveConfigFile();
    }

    public static void addSuggestion(WebSuggestion fileSuggestion, String ...alias)
    {
        if (alias.length > 0)
        {
            for (WebShortcut fileShortcut : WebShortcutsAutocompleter.shortcuts)
            {
                if (fileShortcut.equals(fileSuggestion))
                {
                    fileShortcut.clearAlias();
                    fileShortcut.addAlias(alias);
                    WebShortcutsAutocompleter.saveConfigFile();
                    
                    return;
                }
            }
            
            String displayString = alias[0];
            
            WebShortcut newFileShortcut = new WebShortcut(displayString, fileSuggestion.url.toString(), fileSuggestion.url);
            newFileShortcut.addAlias(alias);
            WebShortcutsAutocompleter.shortcuts.add(newFileShortcut);
            WebShortcutsAutocompleter.saveConfigFile();
        }
    }

    @Override
    public JMenuItem getSystemTrayMenuItem()
    {
        JMenuItem openTraySearchConfigFileMenuItem = new JMenuItem(Messages.getString("TraySearch.OpenWebShortcutsFile")); //$NON-NLS-1$
        
        openTraySearchConfigFileMenuItem.addActionListener(new ActionListener()
        {
            @Override
            public void actionPerformed(ActionEvent e)
            {
                try
                {
                    if (WebShortcutsAutocompleter.configurationFile.canRead())
                	{
                		Desktop.getDesktop().open(WebShortcutsAutocompleter.configurationFile);
                	}
                	else
                	{
                		SearchDialog.showMessageDialog(null, 
                				new FileNotFoundException(WebShortcutsAutocompleter.configurationFile.toString()));

                	}
                }
                catch (IOException e1)
                {
                    SearchDialog.showMessageDialog(null, e1);
                }
            }
        });
        
        return openTraySearchConfigFileMenuItem;
    }
}
