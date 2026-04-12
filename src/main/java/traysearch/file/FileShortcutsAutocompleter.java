package traysearch.file;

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
import traysearch.rsrc.Resources;

public class FileShortcutsAutocompleter implements AutocompleterInterface
{
    public final static File DEFAULT_TRAY_SEARCH_CONFIGURATION_FILE = 
            FileAutocompleter.getFileFromText("%APPDATA%\\TraySearch\\TraySearchShortcuts.txt");

    public static File configurationFile = DEFAULT_TRAY_SEARCH_CONFIGURATION_FILE;

    private static long configFileLastModified = -1L;

    private static final ArrayList<FileShortcut> shortcuts = new ArrayList<FileShortcut>();
    
    static public void loadConfigFile()
    {
        if (!FileShortcutsAutocompleter.configurationFile.exists())
            return;

        long lastModified = FileShortcutsAutocompleter.configurationFile.lastModified();
        
        if (lastModified == FileShortcutsAutocompleter.configFileLastModified)
            return;
        
        FileShortcutsAutocompleter.configFileLastModified = lastModified;
        
        System.out.println("Loading TraySearch file shortcuts file...");
        
        try (BufferedReader configFile = new BufferedReader(new InputStreamReader(
                new FileInputStream(FileShortcutsAutocompleter.configurationFile), "UTF-8")))
        {
            FileShortcutsAutocompleter.shortcuts.clear();
            
            String line;
            
            while ((line = configFile.readLine()) != null)
            {
                line = line.trim().replaceAll("\\s*\t\\s*", "\t");
                
                if (!line.startsWith("#"))
                {
                    int indexOfColon = line.indexOf('\t');
                    
                    if (indexOfColon != -1)
                    {
                        File file = FileAutocompleter.getFileFromText(line.substring(0, indexOfColon).trim());
    
                        String keyList = line.substring(indexOfColon + 1).trim();
                        
                        String displayValue = keyList.replaceAll("\\|.*", "");
                        
                        FileShortcut fileShortcut = new FileShortcut(displayValue.replaceAll("^\\*", ""), file, !displayValue.startsWith("*"));
                        
                        int index = FileShortcutsAutocompleter.shortcuts.indexOf(fileShortcut);
                        
                        if (index != -1)
                            fileShortcut = FileShortcutsAutocompleter.shortcuts.get(index);
                        else
                            FileShortcutsAutocompleter.shortcuts.add(fileShortcut);
                        
                        for (String key : keyList.split("\\|"))
                            fileShortcut.addAlias(key.replaceAll("^\\*", ""));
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
        FileShortcutsAutocompleter.shortcuts.sort(new Comparator<FileShortcut>()
        {
            @Override
            public int compare(FileShortcut o1, FileShortcut o2)
            {
                try
                {
                    return o1.file.getCanonicalPath().compareTo(o2.file.getCanonicalPath());
                }
                catch (IOException e)
                {
                    return o1.file.getPath().compareTo(o2.file.getPath());
                }
            }
        });
        
        System.out.println("Saving TraySearch file shortcuts file");
        
        if (!FileShortcutsAutocompleter.configurationFile.getParentFile().exists())
            FileShortcutsAutocompleter.configurationFile.getParentFile().mkdirs();
        
        try (OutputStreamWriter fw = new OutputStreamWriter(new FileOutputStream(FileShortcutsAutocompleter.configurationFile), "UTF-8"))
        {
            for (FileShortcut fileShortcut : FileShortcutsAutocompleter.shortcuts)
                fw.append(fileShortcut.file + "\t" + (fileShortcut.canBeSavedInHistory() ? "" : "*") + String.join("|", fileShortcut.listAlias()) + System.lineSeparator());
        }
        catch(IOException e)
        {
            SearchDialog.showMessageDialog(null, e);
        }
            
        FileShortcutsAutocompleter.configFileLastModified = FileShortcutsAutocompleter.configurationFile.lastModified();
    }
    
    static public Collection<FileShortcut> listShortcuts()
    {
        return FileShortcutsAutocompleter.shortcuts;
    }

    @Override
    public String getPrefix()
    {
        return null;
    }

    @Override
    public void autocomplete(Autocompleter autocompleter, String text, JFrame parent)
    {
        FileShortcutsAutocompleter.loadConfigFile();
        
        if (text.isEmpty())
            return;
        
        if (text.equals("*"))
        {
            if (FileShortcutsAutocompleter.shortcuts.isEmpty())
                autocompleter.publishSuggestions(new Suggestion.NoSuggestion(
                        Messages.getString("FileShortcutsAutocompleter.NoShortcutsSuggestion"), Resources.InfoIcon));
            
            for (FileShortcut fileShortcut : FileShortcutsAutocompleter.shortcuts)
            {
                autocompleter.publishSuggestions(fileShortcut);
                
                if (autocompleter.wasCancelled())
                    return;
            }
        }
        else
        {
            String simplifiedText = FileAutocompleter.simplifyKeyName(text);
            
            for (FileShortcut fileShortcut : FileShortcutsAutocompleter.shortcuts)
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
        
        for (FileShortcut fileShortcut : new ArrayList<FileShortcut>(FileShortcutsAutocompleter.shortcuts))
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

    public static void removeSuggestion(FileShortcut key)
    {
        FileShortcutsAutocompleter.shortcuts.remove(key);
        FileShortcutsAutocompleter.saveConfigFile();
    }

    public static void addSuggestion(FileSuggestion fileSuggestion, String ...alias)
    {
        if (alias.length > 0)
        {
            for (FileShortcut fileShortcut : FileShortcutsAutocompleter.shortcuts)
            {
                if (fileShortcut.equals(fileSuggestion))
                {
                    fileShortcut.clearAlias();
                    fileShortcut.addAlias(alias);
                    FileShortcutsAutocompleter.saveConfigFile();
                    
                    return;
                }
            }
            
            String displayString = alias[0];
            
            FileShortcut newFileShortcut = new FileShortcut(displayString, fileSuggestion.file, !displayString.startsWith("*"));
            newFileShortcut.addAlias(alias);
            FileShortcutsAutocompleter.shortcuts.add(newFileShortcut);
            FileShortcutsAutocompleter.saveConfigFile();
        }
    }

    @Override
    public JMenuItem getSystemTrayMenuItem()
    {
        JMenuItem openTraySearchConfigFileMenuItem = new JMenuItem(Messages.getString("TraySearch.OpenFileShortcutsFile")); //$NON-NLS-1$
        
        openTraySearchConfigFileMenuItem.addActionListener(new ActionListener()
        {
            @Override
            public void actionPerformed(ActionEvent e)
            {
                try
                {
                	if (FileShortcutsAutocompleter.configurationFile.canRead())
                	{
                		Desktop.getDesktop().open(FileShortcutsAutocompleter.configurationFile);
                	}
                	else
                	{
                		SearchDialog.showMessageDialog(null, 
                				new FileNotFoundException(FileShortcutsAutocompleter.configurationFile.toString()));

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
